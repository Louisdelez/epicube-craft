# Audit des mods de cuisine, de cultures, de bêtes et de corps

> Note de lecture du 1er janvier 2027, écrite en lisant le code des mods. Retour au [plan des mods](../plan-mods.md). Les chemins de mods
> partent du dépôt de chaque mod, dans la version lue ; les chemins `science/`, `shared/`, `server/` et `client/` sont les nôtres. Les
> mécanismes sont décrits avec nos mots : aucun code, aucun texte et aucune image n'ont été recopiés.

Étude du **vrai code** des mods. But : dire ce que nous avons déjà, ce qui manque, quels vrais ustensiles et quels vrais
gestes ajouter. Je n'écris pas le plan et aucun code du jeu.

Les nombres entre parenthèses avec un chemin (`depot/.../Fichier.java:ligne`) sont lus dans le code. Les valeurs réelles
portent leur source. Quand je n'ai pas pu lire ou vérifier, je le dis (partie 5).

## 1. Mods lus

`lu` = lu dans le code (configuration, constantes, classes des machines, fichiers de recettes).

| mod | dépôt et version lus | licence | téléch. | ce qu'il apporte | lu ? |
|---|---|---|---|---|---|
| TerraFirmaCraft | TFC/TFC, 1.21 | EUPL-1.2 | 790 k | nutrition 5 familles, péremption, marmite, tonneau, fromage, familiarité | oui |
| Firmalife | eerussianguy/firmalife | MIT | 289 k | cave, séchoir, fumoir, four à pain, ruche à maladies, millésime du vin | oui |
| Farmer's Delight | vectorwing/FarmersDelight 1.3.5 | MIT | 27 M | marmite 6 cases, planche à découper, poêle tenue en main, compost | oui |
| Extra Delight | Lance5057/ExtraDelight | CC-BY-NC-SA | 268 k | four, saladier battu, mortier, pressoir, cuve, évaporateur, glacière | oui |
| Cuisine Delight | LightLand/Cuisine-Delight | LGPL-2.1 | 1,9 M | cuisson libre : fenêtre de temps par ingrédient, spatule, assiette | oui |
| Cuisine (Snownee) | Snownee/Cuisine 1.12 | MIT | 866 k (CF) | découpe en 8 formes, wok, matières+épices+effets, savoir-faire | oui |
| Kaleidoscope Cookery | KaleidoscopeMods/Cookery | CC-BY-NC-SA | 7,3 M | wok huilé, cuiseur vapeur, meule tirée par une bête, note du plat | oui |
| Kaleidoscope Tavern | KaleidoscopeMods/KaleidoscopeTavern | CC-BY-NC-SA | 2,0 M | fût, bac à fouler, shaker | oui |
| Let's Do Vinery | Let-s-Do-Collection/vinery 1.5.7 | custom | 13 M | foulage aux pieds, cuve, fût, âge du vin, cave | oui |
| Let's Do Meadow | Let-s-Do-Collection/Meadow 1.4.13 | custom | 8,4 M | presse à fromage, fondue, bidon à lait, chaudron en bois, feutrage | oui |
| Let's Do Farm & Charm | Let-s-Do/FarmAndCharm 1.1.32 | custom | 8,4 M | hachoir, séchoir, rôtissoire, abreuvoir, puits, arroseur | oui |
| Let's Do HerbalBrews | Let-s-Do-Collection/HerbalBrews 1.2.0 | custom | 9,5 M | bouilloire à thé (eau + chaleur), séchage des feuilles | oui |
| Brewin' and Chewin' | Monad-Modding/BrewinAndChewin | ARR | 4,0 M | fût, chaleur = blocs chauds moins froids, meule de fromage | oui |
| Hearth & Harvest | AlabasterLeking/Hearth-And-Harvest | MIT | 201 k | fût vieilli, ferment, foulage, entaille d'arbre, fumier, sel | oui |
| Caupona | TeamMoegMC/Caupona | GPL-3.0 | 59 k | marmite romaine à densité, hypocauste, cheminée à suie, plomb dans le vin | oui |
| Vintage Delight | ribs498/VintageDelight | GPL-3.0 | 2,4 M | ferments longs (œuf de cent ans 216 000 tics), pressoir, cloche | oui |
| Expanded Delight | ianm1647/expandeddelight | MIT | 7,3 M | sel en minerai, meule de fromage, jus | oui |
| Barbeque's Delight | LightLand/BarbequesDelight | MIT | 3,9 M | brochettes : 2 à 4 pièces + garniture, grillade 160 à 360 tics | oui |
| Cooking for Blockheads | TwelveIterations/CFB | ARR | 1,3 M | cuisine en réseau, livre de recettes, four à deux réglages | oui |
| Create: Ratatouille | TeamStarfruit/Ratatouille | ARR | 501 k | batteuse, pressoir, tour à compost (gaz), moules, four à ventilateur | oui |
| Create Café | 1mphuls3/CreateCafe | GPL-2.0 | 492 k | torréfaction, broyage du manioc, infusions au mélangeur chauffé | oui |
| Create: Factory | Antop90fr1/CreateFactory | MIT | 1,6 M | pâte à gâteau, gaufrier, remplissage au sirop | oui |
| Create: Food | AverageAnime/create-food | GPL-3.0 | 1,2 M | friture en bassin (125 mB d'huile par pièce) | oui |
| Slice & Dice | PssbleTrngle/SliceAndDice | custom | 8,5 M | automatise la planche et la marmite de Farmer's Delight | oui |
| Create Central Kitchen | DragonsPlus/CentralKitchen | LGPL-3.0 | 6,0 M | relie les machines de cuisine aux rouages de Create | oui |
| Cold Sweat | Momo-Softworks/Cold-Sweat | GPL-3.0 | 1,3 M | température du corps et du lieu, isolation cousue, âtre, acclimatation | oui |
| Tough As Nails | Glitchfiend/ToughAsNails | ARR | 2,4 M | soif en 20 crans, boire à la main, chaud/froid, épuisement | oui |
| Serene Seasons | Glitchfiend/SereneSeasons | ARR | 8,4 M | 12 sous-saisons de 8 jours, cultures hors saison, fertilité | oui |
| Diet | TheIllusiveC4/Diet | LGPL-3.0 | 2,8 M | groupes d'aliments en pourcentage, bonus selon la variété | oui |
| AppleSkin | squeek502/AppleSkin | Unlicense | 106 M | montre la satiété et la valeur réelle des aliments | oui |
| First Aid | ichttt/FirstAid | GPL-3.0 | 694 k | 6 parties du corps, saignement, attelle, morphine, réanimation | oui |
| Spoiled | Mrbysco/Spoiled | MIT | 55 k | les aliments pourrissent dans les coffres, froid ralentit | oui |
| Productive Bees | JDKDigital/productive-bees | ARR | 292 k | centrifugeuse, couvoir, chambre d'élevage, ruches par espèce | oui |
| Growthcraft | GrowthcraftCE/Growthcraft-1.20 | LGPL-2.1 | 1,6 M (CF) | levures nommées, bocal à culture, touraille, presse à fromage | oui |
| Animania | capnkirok/animaniamod | ARR | 12,5 M (CF) | faim, soif, jeu, sel : une bête mal tenue ne se reproduit pas | oui |
| Some Assembly Required | someassemblyrequired | MIT | 587 k | sandwich monté pièce par pièce puis pressé | oui |
| Create Integrated Farming | DragonsPlus/CIF | LGPL-3.0 | 566 k | perchoirs, moissonneuse aspirante, filet de pêche automatique | oui |
| Create Egg Production | upo/createeggproduction | MIT | 186 k | ramasse-œufs et couveuse (œuf créé de rien) | oui |
| Create: Biotech | create-biotech | MIT | 199 k | animaux en boîte montés sur un axe | oui |
| Forestry | ForestryMC/ForestryMC | LGPL-3.0 | 41 k | génétique des abeilles (allèles, mutations), fermenteur, pressoir | en partie |
| AgriCraft | AgriCraft/AgriCraft | MIT | 34 k | graines à caractères (croissance, gain, force), croisement, treillis | en partie |
| Aquaculture | TeamMetallurgy/Aquaculture | ARR | 1,5 M | poissons par biome, appâts, cannes, filet, poids du poisson | en partie |
| Tide | Lightning-64/Tide-2 | MPL-2.0 | 1,8 M | pêche à l'heure et au lieu, appâts, mini-jeu de ferrage | en partie |
| Fishing Real | ExpensiveKoala/Fishing-Real | MIT | 3,6 M | tension de la ligne, fatigue du poisson | en partie |
| Salt | mortuusars/Salt | MIT | 307 k | sel par évaporation, saler les aliments | en partie |
| Quality Food | SiverDX/quality_food | MIT | 308 k | qualité par la fraîcheur, conserves en bocal | en partie |
| Culinary Construct | illusivesoulworks/culinaryconstruct | LGPL-3.0 | 355 k | sandwich libre : somme des ingrédients, nom composé | en partie |
| Let's Do Brewery | Patbox/brewery | LGPL-3.0 | 182 k | brassage en deux temps, alcool qui monte | en partie |
| Vintner | zenithgb/vintner | custom | 1,8 k | cépages, millésimes, cave | en partie |
| Manure | Serilum/Manure | ARR | 114 k | les bêtes nourries lâchent du fumier | en partie |
| Crop Critters | Yelf42/cropcritters | ARR | 115 k | ravageurs des champs, prédateurs utiles | en partie |
| DragN's Livestock | DragN0007/Overhauled-Livestock | ARR | 128 k | races réelles, robes, génétique du cheval | en partie |
| Grounded | AstralOrdana/grounded | GPL-3.0 | 24 k | qualité du sol, besoin d'eau | en partie |
| Productive Trees | JDKDigital/productivetrees | ARR | 80 k | 100 fruitiers et noyers, greffe, pressoir à fruits | en partie |

## 2. Mécanismes

Pour chaque mécanisme : ce que fait le mod, la vraie loi, l'écart, le verdict, ce que nous avons, ce qu'il faut construire.
Les lots RV/RN/RS/RD/RT cités sont ceux de `docs/plan-realisme-astral/` déjà prévus chez nous.

### A. La cuisine

<a id="a1"></a>

#### A1. Découper : la forme change la cuisson
- **Dans notre plan** : [RV38](../plan-realisme-astral/06-vivant.md).
- **Mods** : Cuisine (Snownee), Farmer's Delight et toutes ses suites, Farm & Charm, Kaleidoscope Cookery, Extra Delight.
- **Ce que font les mods** : Cuisine compte les coups de couteau en deux sens et en tire 8 formes
  (`cuisine/src/main/java/snownee/cuisine/api/Form.java`) : `byActions` rend `PASTE` au-dessus de 18 coups, `MINCED` au-dessus
  de 15, `DICED` si plus de 5 dans les deux sens, `SHREDDED` si 6 et 2, `SLICED` si 6 et 0, `CUBED` dès 1 coup. Chaque forme
  porte un `heatAbsorptionModifier` : c'est le seul mod qui relie la découpe à la chaleur.
  Farm & Charm compte les coups par outil : couperet en fer 5 coups, en diamant 3, en netherite 1
  (`farmandcharm/.../FarmAndCharmConfig.java:273-275`). Farmer's Delight a 72 recettes de découpe, sous-produits à
  10 à 75 % de chance ; Extra Delight en a 99. Ailleurs la découpe est une recette : un objet entre, deux sortent.
- **Dans la réalité** : la découpe multiplie la surface d'échange. Un cube de côté a a S/V = 6/a : passer de 20 mm à 5 mm
  multiplie la surface par 4 à masse égale. Le temps de cuisson à cœur suit l'épaisseur au carré (Fourier, t ≈ L²/α) :
  diviser l'épaisseur par 2 divise le temps par 4. La diffusivité thermique des aliments humides vaut 1,0 à 1,5 ×10⁻⁷ m²/s
  (jus de pomme 1,05 ×10⁻⁷ m²/s à 5 °C, table Engineering ToolBox, foodstuff-thermal-diffusivity-d_2176) ;
  la dispersion des valeurs publiées pour la viande est grande (revue Dyna 2006), donc une valeur unique serait fausse.
- **Écart** : les mods donnent un temps fixe par recette, sans rapport avec l'épaisseur. Un dé de 5 mm et un rôti de 80 mm
  cuisent pareil : faux d'un facteur 250 (80²/5²).
- **Verdict** : **refaire selon la loi**. Garder l'idée des formes de Cuisine, mais la forme n'est pas un nom : c'est une
  épaisseur et une surface, et le noyau en tire le temps de cuisson.
- **Chez nous** : manque. `shared/src/cuisson.rs` ne connaît que la température de l'air et un temps par objet
  (`Cuisson{sort,bas,bon,haut,temps}`, `cuite`) ; il n'y a ni épaisseur, ni cœur, ni perte d'eau. Lot **RV38** (cuisine
  libre) prévoit le mélange, pas la découpe. Rien dans `science/src/vivant/aliment.rs` ne porte une taille.
- **À construire à l'atelier** :
  - couteau de cuisine : lame acier 200 × 40 × 2 mm (0,13 kg) + manche bois 120 × 30 × 20 mm → **0,18 kg** ;
  - couperet : lame acier 180 × 90 × 4 mm → **0,60 kg** ;
  - planche à découper : hêtre 500 × 350 × 40 mm → **4,9 kg** ;
  - pierre à aiguiser : grès 200 × 50 × 25 mm → **0,6 kg** (le fil s'émousse, lot RS27 le prévoit pour les outils).
- **Vrais gestes** : tenir la pièce, frapper, faire tourner ; l'épaisseur obtenue dépend du fil de la lame et du nombre de
  coups. Le geste sort une **pile de morceaux pesée**, pas un « objet tranché ».

<a id="a2"></a>

#### A2. Bouillir : la marmite
- **Dans notre plan** : [RV38](../plan-realisme-astral/06-vivant.md), [MO77](09-cuisine-et-vivant.md#mo77).
- **Mods** : TerraFirmaCraft, Farmer's Delight, Caupona, Meadow, Farm & Charm, Kaleidoscope Cookery (marmite et wok).
- **Ce que font les mods** : TFC exige 100 tics d'attente avant l'ébullition puis cuit 1 seau d'eau avec 5 ingrédients
  (`PotBlockEntity`), les soupes libres demandent 3 à 5 ingrédients, 100 mB d'eau et 1 heure à 300 °C
  (`terrafirmacraft/src/data/.../PotRecipes.java:137`) ; la soupe rend 4 de faim et hérite d'une péremption de 3,5 jours
  (`SoupPotRecipe.java:50-51`), nutriments ×1,2 divisés par le nombre de parts (:97), parts = n/2 + 1.
  Farmer's Delight chauffe ou ne chauffe pas : un bloc marqué chaud dessous, rien d'autre
  (`farmersdelight/.../HeatableBlockEntity.java:19`) ; sans chaleur l'avancement retombe de 2 par tic
  (`CookingPotBlockEntity.java:218-221`). Caupona est le plus fin : la marmite tient 1 250 mB, compte les parts de 250 mB,
  calcule une **densité** (ingrédients ÷ parts) et refuse au-delà de 3 (`caupona/.../StewPotBlockEntity.java:457`) ;
  le temps de cuisson est proportionnel au volume (`:410`), minimum 200 tics (`CPConfig.java:115`).
  Meadow fait gagner 15 % de temps chaque fois qu'on **écume** la marmite (`MeadowConfig:169`).
- **Dans la réalité** : l'eau bout à 100 °C au niveau de la mer et vers 93 °C à 2 000 m. Chauffer 1 L de 20 à 100 °C prend
  4,18 kJ/(kg·K) × 80 K = **335 kJ** ; en évaporer 1 kg en prend **2 257 kJ** de plus. La cuisson à l'eau ne dépasse jamais
  100 °C tant qu'il reste de l'eau : c'est pour cela qu'on ne brunit pas dans l'eau.
  Temps de sûreté usuels (FSIS / foodsafety.gov) : 63 °C à cœur pour un morceau entier avec 3 min de repos, 71 °C pour une
  viande hachée, 74 °C pour la volaille.
- **Écart** : aucun mod ne compte l'énergie : la marmite de Farmer's Delight bout sur une bougie comme sur un brasier.
  Caupona est le seul à lier le temps au volume, sans jamais calculer une puissance.
- **Verdict** : **refaire selon la loi** (l'eau, la chaleur et la masse sont déjà chez nous) ; **reprendre** la densité de
  Caupona (le rapport matière/eau fait la différence entre un bouillon, une soupe et une purée) et **reprendre** l'écumage.
- **Chez nous** : en partie. `science/src/vivant/aliment.rs::melange` mêle déjà des aliments, `cuit(chaleur)` baisse la
  vitamine C de 50 % et la B1 de 30 % selon la chaleur, `shared/src/temps.rs` donne des durées fixes (riz 40 min,
  viande 25 min). Mais `server/src/chaudron.rs` (`kama_use:152`) ne cuit rien : il ne fait que de l'eau, de la lave ou de la
  neige. Lot **RV38** prévoit les milieux eau/vapeur/braise/huile/four et le nom composé ; lot **RD17** prévoit la valeur
  selon le milieu. Manque : la puissance du foyer et la température à cœur.
- **À construire à l'atelier** :
  - marmite en fonte 10 L : paroi 4 mm, Ø 240 mm, h 220 mm → **7 kg** avec le couvercle (fonderie, lot atelier des machines) ;
  - chaudron en cuivre 30 L : tôle 1,5 mm martelée, Ø 400 mm → **9 kg** (c'est notre chaudron actuel) ;
  - pot de terre 3 L : argile cuite 8 mm → **1,6 kg**, se fend au choc thermique ;
  - écumoire : tôle d'acier percée Ø 120 mm + manche 400 mm → **0,25 kg** ;
  - trépied de foyer : 3 barres d'acier Ø 12 mm, h 300 mm → **1,8 kg**.
- **Vrais gestes** : remplir d'eau pesée, poser sur le foyer, attendre l'ébullition (elle dépend de la puissance),
  ajouter les morceaux, écumer, remuer, goûter, verser à la louche dans une assiette pesée.

<a id="a3"></a>

#### A3. Faire revenir : poêle et wok
- **Dans notre plan** : [RV38](../plan-realisme-astral/06-vivant.md).
- **Mods** : Cuisine Delight, Kaleidoscope Cookery, Cuisine (Snownee), Farmer's Delight (poêle), Ex Sartagine.
- **Ce que font les mods** : **Cuisine Delight** est le meilleur de tous. Chaque ingrédient porte une fenêtre de cuisson
  (`cuisine-delight/.../CDConfigGen.java:35-85`) : bœuf/mouton cru avant 180 tics, bon jusqu'à 240, brûlé si on ne remue pas
  pendant 80 tics ; porc 240/360 ; poulet et lapin 180/240 ; œuf 60/240 ; poisson 60/120/40 ; pomme de terre 180/360 ;
  betterave et carotte 240/360 ; champignon 60/360 ; pomme 0/80. Chaque entrée porte aussi une pénalité de cru
  (0,2 à 1,0) et de trop cuit (0,2 à 0,5), une taille et une valeur nutritive (`IngredientConfig.java:75-79`).
  La note finale est `1 − pénalité/taille` (`CookedFoodData.java:36`) : en dessous de 60 le plat ne nourrit plus, à 100 il
  donne un bonus de perfection de 0,5 et un bonus de variété de 0,2 par type d'aliment (`CDConfig.java:44-49`).
  La spatule remue (`SpatulaItem.java:28`, 20 tics d'animation) et remet à zéro le compteur de brûlé.
  **Kaleidoscope Cookery** demande d'abord de l'huile, puis les ingrédients, puis le sauté : 60 s pour garnir,
  40 s pour sortir du wok, 20 s avant que ça brûle (`PotBlockEntity.java:63-65`), et il sort du charbon de bois quand on
  oublie. La note du plat est un **cosinus** entre le vecteur des quantités versées et un vecteur de recette tiré du
  hasard du monde, élevé à la puissance 4, fois un facteur de quantité 0,8 + 0,2 × n/9 (`QualityEvaluator.java`) ; quatre
  crans (0,95 / 0,82 / 0,55 / 0) qui multiplient le rendement par 3, 2, 1, 1 (`Quality.java`).
- **Dans la réalité** : la poêle cuit par contact, entre 140 et 200 °C. Les réactions de Maillard commencent vers 140 °C
  et c'est là que vient le goût de grillé ; au-dessus du point de fumée l'huile se dégrade. Comme l'eau s'évapore à la
  surface, tant que la pièce est mouillée sa surface reste sous 100 °C : il faut sécher avant de dorer.
- **Écart** : les mods mesurent un temps, jamais une température de surface. Aucun ne fait perdre de masse à l'aliment.
- **Verdict** : **reprendre** la fenêtre de cuisson par ingrédient de Cuisine Delight (c'est exactement notre besoin) et
  le geste de remuer ; **écarter** la note au cosinus de Kaleidoscope (une recette tirée au hasard du monde est un secret
  arbitraire, pas une loi) ; **refaire selon la loi** : la note vient de la température atteinte et du temps passé.
- **Chez nous** : manque presque tout. `shared/src/cuisson.rs` a bien trois seuils (`bas`/`bon`/`haut` : 90/180/320 °C pour
  la nourriture) mais pas par ingrédient, et `cuite` rend un objet pour un objet sans perte d'eau. Lot **RV38**.
- **À construire à l'atelier** :
  - poêle en fonte Ø 300 mm, fond 5 mm, manche plat → **3,5 kg** ;
  - wok en tôle d'acier 1,5 mm, Ø 360 mm → **2,0 kg** ;
  - spatule en bois 350 mm → **0,12 kg** ; louche en fer étamé → **0,3 kg** ;
  - burette à huile en terre 0,5 L → **0,7 kg**.
- **Vrais gestes** : chauffer à vide, verser l'huile (elle fume si c'est trop chaud), poser, attendre, remuer, sauter,
  saler, sortir. Le bruit et la fumée disent l'état : pas de barre de progression.

<a id="a4"></a>

#### A4. Frire
- **Dans notre plan** : [RV38](../plan-realisme-astral/06-vivant.md), [MO77](09-cuisine-et-vivant.md#mo77).
- **Mods** : Create: Food (bassin de friture), Create Deepfried, Extra Delight, Farm & Charm, Kaleidoscope (wok huilé).
- **Ce que font les mods** : Create: Food consomme **125 mB d'huile par pièce** et exige un bloc chauffé
  (`create-food-multiloader/.../recipe/deep_frying/*.json`, `heat_requirement: heated`) ; l'huile n'est jamais usée ni
  salie. Extra Delight fait la friture au four avec une étiquette `#extradelight:frying_oil` et un temps fixe de 100 à
  400 tics. Kaleidoscope met une burette de 256 doses (`OilPotBlockEntity.java:21`) et une bassine émaillée de 32
  (`EnamelBasinBlock.java:48`) ; l'huile posée dans le wok dure une fournée.
- **Dans la réalité** : on frit entre **170 et 190 °C** ; le point de fumée des huiles raffinées va de 204 °C (colza) à
  232 °C (arachide, son de riz) et 271 °C (avocat) ; une huile vieillie fume plus bas car ses acides gras libres montent
  (table « Smoke point », valeurs usuelles des huiles de friture). L'eau de l'aliment part en vapeur : la croûte se forme
  quand la surface dépasse 100 °C. Une frite perd 10 à 15 % de son poids en eau et prend 8 à 12 % d'huile.
- **Écart** : l'huile des mods ne chauffe pas, ne fume pas, ne s'use pas et ne se charge pas d'eau ; la pièce ne perd pas
  de masse et ne prend pas de gras. Chiffre par chiffre : 125 mB par beignet est du même ordre que la vraie absorption
  (10 g d'huile pour 100 g), mais pour la mauvaise raison (l'huile est « consommée », pas absorbée).
- **Verdict** : **refaire selon la loi** : l'huile est une matière du noyau avec une masse, une température, un point de
  fumée et une usure ; ce qui disparaît du bain est ce qui est entré dans l'aliment.
- **Chez nous** : en partie. `shared/src/usa/machines.rs` a une **friteuse** qui cuit en 4 à 14 min et un foyer correct
  (155 à 192 °C, brûle à 215 °C, `foyer()`), mais la recette est fixe et l'huile n'existe pas comme matière consommée.
  Lots **RV38** (milieu huile) et **RD17** (valeur selon le milieu).
- **À construire à l'atelier** : cuve en acier 15 L, tôle 2 mm, 350 × 300 × 200 mm → **9 kg** ; panier en fil d'acier
  Ø 250 mm → **0,9 kg** ; écumoire araignée → **0,2 kg** ; couvercle (feu d'huile). Le bain de 10 L d'huile pèse **9,2 kg**.
- **Vrais gestes** : chauffer l'huile, sécher la pièce, plonger (la température chute puis remonte), égoutter, saler.
  Filtrer l'huile entre deux usages, la jeter quand elle est brune.

<a id="a5"></a>

#### A5. Cuire à la vapeur
- **Dans notre plan** : [RV38](../plan-realisme-astral/06-vivant.md).
- **Mods** : Kaleidoscope Cookery (panier empilé), Cuisine (wok couvert), Farmer's Delight (aucun).
- **Ce que font les mods** : Kaleidoscope empile des paniers de bambou : 4 niveaux de chaleur
  (`SteamerBlockEntity.java:42`), chaque panier garde son propre avancement et son propre temps par case, et il faut le
  **couvercle** (`HAS_LID`) pour que la cuisson tienne (`:340-344`) ; un panier posé sur un autre hérite de la vapeur du
  dessous (`:101-122`). Le plateau de bambou sèche en 1 200 tics (`BambooTrayRecipeSerializer.java:15`).
- **Dans la réalité** : la vapeur cède sa chaleur latente en se condensant : **2 257 kJ/kg à 100 °C**, soit 5,6 fois plus
  que le refroidissement de la même eau de 100 à 0 °C. C'est pourquoi la vapeur cuit plus vite que l'eau bouillante à
  surface égale, tout en restant à 100 °C. Elle lessive moins : les pertes en vitamine C sont plus faibles à la vapeur
  qu'à l'eau (USDA, *Table of Nutrient Retention Factors*, release 6 — je n'ai pas pu lire la table ligne à ligne, voir 5).
- **Écart** : l'empilement et le couvercle sont justes ; la chaleur latente n'est jamais comptée.
- **Verdict** : **reprendre** l'empilement et le couvercle ; **refaire selon la loi** le transfert (condensation).
- **Chez nous** : manque. Le lot **RV38** nomme bien le milieu « vapeur » mais rien n'est écrit ; `science/src/fluides`
  ne condense pas encore sur un solide (lot RS25 pour la température d'un lieu clos).
- **À construire à l'atelier** : panier vapeur en lattes de bambou Ø 300 × 80 mm → **0,8 kg** (3 paniers + couvercle :
  **3,2 kg**) ; ou couscoussier en cuivre étamé 2 étages Ø 280 mm → **4,5 kg** ; linge de coton pour le fond → 0,1 kg.
- **Vrais gestes** : mettre 2 cm d'eau, poser les paniers, couvrir, compter ; ajouter de l'eau avant qu'elle manque.

<a id="a6"></a>

#### A6. Griller et rôtir à la broche
- **Dans notre plan** : [RV38](../plan-realisme-astral/06-vivant.md), [MO77](09-cuisine-et-vivant.md#mo77).
- **Mods** : Barbeque's Delight, Kaleidoscope Grilling, Kaleidoscope Cookery (broche à shawarma), TFC (gril), Caupona.
- **Ce que font les mods** : Barbeque's Delight fait une brochette de 2 à 4 pièces plus 0 à 2 garnitures sur un bâton
  (`barbequesdelight/.../recipe/skewering/*.json`), puis grille 160 à 360 tics (8 à 18 s) selon la pièce
  (`recipe/grilling/*.json`) ; la broche de Kaleidoscope tient 8 pièces (`ShawarmaSpitBlockEntity.java:25`) que l'on
  tranche une à une. TFC donne un **trait de cuisson** à l'aliment : grillé au charbon ×1,25 de conservation,
  grillé au bois ×0,8, brûlé ×2,5 (`terrafirmacraft/.../ServerConfig.java:692-701`).
- **Dans la réalité** : le gril cuit surtout par **rayonnement** : P = εσ(T⁴ − T⁴) ; un lit de braise à 700 °C (973 K)
  rayonne ≈ 50 kW/m², ce qui porte la surface de la viande au-dessus de 150 °C et la brunit, pendant que le cœur monte
  lentement. D'où la règle réelle : fort pour saisir, doux pour finir. Les cibles de sûreté restent 63 / 71 / 74 °C
  (morceau entier, haché, volaille ; FSIS).
- **Écart** : les mods ne connaissent ni distance au feu, ni rayonnement, ni deux températures (surface et cœur).
- **Verdict** : **refaire selon la loi** ; **reprendre** le geste de tourner la broche et l'idée TFC d'un trait laissé par
  le mode de cuisson (fumée, charbon, brûlé) qui change la conservation.
- **Chez nous** : en partie. `shared/src/usa/machines.rs` et `server/src/fours.rs` ont un gril à 250–300 °C et un foyer
  avec `vent_ici`, mais la cuisson reste « un objet → un objet ». Lot **RV38**, **RS27** (sécher/cuire selon les lois).
- **À construire à l'atelier** : gril en barres d'acier Ø 8 mm, 600 × 400 mm → **4,2 kg** ; broche en acier carré 12 mm,
  1 m, avec manivelle → **1,4 kg** ; deux chenets en fonte → **6 kg** ; lèchefrite en tôle → **1,8 kg**.
- **Vrais gestes** : faire le lit de braise, régler la hauteur, poser, tourner, arroser du jus, reposer la viande.

<a id="a7"></a>

#### A7. Le four et le pain
- **Dans notre plan** : [MO74](09-cuisine-et-vivant.md#mo74).
- **Mods** : Firmalife (four à cuire), Extra Delight (four), Cooking for Blockheads, Create: Factory, TFC, Caupona.
- **Ce que font les mods** : Firmalife exige de **sécher le four** 2 000 tics à 600 °C avant de s'en servir et une pelle
  de boulanger, sinon le pain brûle (`firmalife/.../FLServerConfig.java:54-56`) ; le pain cuit 1 000 tics à 200 °C, les
  biscuits et la torréfaction du cacao à 400 °C (`firmalife/src/generated/.../recipe/oven/*.json`).
  Extra Delight cuit au four de 400 à 1 600 tics selon le plat, avec un **moule** qui n'est pas consommé
  (`recipe/oven/*.json`, 248 recettes) : gâteau 800 tics, 7 pains d'un coup avec 7 pâtons.
  Cooking for Blockheads a deux réglages seulement : un multiplicateur de combustible et un de temps
  (`CookingForBlockheadsConfig.java:33-36`). TFC cuit **tout** à 200 °C et brûle le pain à 700 °C
  (`src/data/.../HeatRecipes.java`). Caupona empile les pâtons (`CPConfig.java:64-66`).
- **Dans la réalité** : le four à pain est une masse chaude qui rayonne ; on enfourne à **230 à 250 °C** et la mie finit
  à **96 à 98 °C** (elle ne peut pas dépasser 100 °C tant qu'elle est humide). La pâte lève à 24 à 26 °C ; la levure
  double le volume en 1 à 2 h selon la température. Le pain perd 10 à 15 % de sa masse à la cuisson (eau évaporée).
- **Écart** : les mods ne font ni lever, ni perdre de masse, ni chauffer la masse du four. Firmalife est le seul à
  demander un préchauffage, et il a raison sur le principe.
- **Verdict** : **reprendre** le préchauffage et la pelle ; **refaire selon la loi** le reste (inertie des briques,
  perte d'eau, levée selon la température).
- **Chez nous** : en partie. `server/src/fours.rs::tick_furnaces` et `ouvrage_de` tiennent déjà un four maçonné avec
  cendrier, grille, foyer, guichet et cheminée (plan-ateliers) ; `shared/src/cuisson.rs` donne 90/180/320 °C pour la
  nourriture. Manque : la **pâte** (hydratation, levée), la perte de masse, la chaleur accumulée dans les briques.
  Lots **RV38**, **RS25** (température d'un lieu clos), **RS27**.
- **À construire à l'atelier** :
  - four à pain : sole 1,2 × 1,2 m et voûte h 0,45 m en briques réfractaires 220 × 110 × 65 mm (3,0 kg pièce), ≈ 250
    briques → **750 kg**, plus 300 kg de chape isolante ; il tient la chaleur 6 à 8 h ;
  - pétrin en bois : chêne 900 × 500 × 350 mm → **35 kg** ;
  - pelle de boulanger : hêtre, plateau 400 × 350 mm, manche 1,5 m → **2,2 kg** ;
  - banneton en osier Ø 220 mm → **0,35 kg** ; racloir en acier 120 × 80 × 1 mm → **0,08 kg**.
- **Vrais gestes** : peser la farine et l'eau, pétrir (le temps compte), laisser lever au chaud, façonner, laisser
  pointer, inciser, enfourner à la pelle, écouter le son de la croûte, laisser refroidir sur une grille.

<a id="a8"></a>

#### A8. Moudre, tamiser, piler
- **Dans notre plan** : [MO12](02-travailler-la-matiere.md#mo12), [RV45](../plan-realisme-astral/06-vivant.md).
- **Mods** : Kaleidoscope Cookery (meule tirée par une bête), Cuisine (moulin à manivelle), Extra Delight (mortier),
  Create (broyeur et meule), Create Café, Ratatouille (batteuse), Horse Powered, Create Horse Power.
- **Ce que font les mods** : la meule de Kaleidoscope se lie à une **bête attelée** : elle tourne en 200 tics par tour
  (`MillstoneBlockEntity.java:87`, `degPerTick = 360/rotSpeedTick`) et accepte 8 pièces (`:60`) ; l'animal est enregistré
  par un `MillstoneBindableData`. Le moulin de Cuisine tourne en 160 tics par cycle
  (`cuisine/.../CuisineConfig.java:103`). Le mortier d'Extra Delight demande 4 à 8 coups de pilon
  (`recipe/mortar/*.json`), le presse-agrumes 8 coups (`JuicerBlockEntity.java:202`). La batteuse de Ratatouille sépare
  le grain de la paille en 200 tics. Create moud le blé en farine en 150 tics avec 25 % de son.
- **Dans la réalité** : une meule de pierre à bras donne **5 à 15 kg de farine par heure** pour une personne ; un moulin
  à eau de village fait 100 à 300 kg/h. Le blutage sépare le son : le taux d'extraction va de 100 % (farine complète) à
  75 % (farine blanche). La puissance utile d'un adulte à la manivelle est d'environ **75 W** en continu ; un cheval
  fournit ≈ 750 W en pointe et 400 à 500 W en continu. Un bœuf tire 10 à 12 % de son poids, un cheval ou un âne
  12 à 14 % (FAO, *Animal traction*, fao.org/4/W0613T/w0613T0g.htm).
- **Écart** : les mods ne comptent ni couple, ni puissance, ni rendement d'extraction ; la meule tourne à la même vitesse
  avec un poney ou un percheron.
- **Verdict** : **reprendre** l'idée de la bête attelée à la meule (elle est juste et rare) ; **refaire selon la loi**
  avec le couple, la vitesse et la force de trait réelle ; **reprendre** le blutage (son + farine).
- **Chez nous** : en partie. `shared/src/usa/machines.rs` a un moulin à maïs (semoule, farine), `BRAS` = 75 W et
  `tour()` compte les joules par tour de manivelle ; `docs/plan-ateliers.md` a un broyeur. Manque : le taux d'extraction,
  le tamis, et l'attelage d'une bête à une machine. Lots **RV45** (labour et charroi, joug et harnais) et **RN43**.
- **À construire à l'atelier** : meule dormante et meule courante en granite Ø 600 × 120 mm → **90 kg** pièce
  (**180 kg** la paire) ; bâti en chêne 1,2 × 1,2 m → 120 kg ; arbre en chêne Ø 120 mm ; tamis : cadre 400 mm + toile
  de soie 0,2 mm → **0,9 kg** ; mortier en pierre Ø 200 mm → **4 kg** + pilon **0,6 kg**.
- **Vrais gestes** : verser le grain dans l'œillard, tourner (ou atteler), récolter la mouture, tamiser, repasser le son.

<a id="a9"></a>

#### A9. Presser : jus, huile, cidre
- **Dans notre plan** : [MO18](02-travailler-la-matiere.md#mo18).
- **Mods** : Vinery (pressoir à pommes), Hearth & Harvest (bac à fouler), Kaleidoscope Tavern (bac), Extra Delight
  (presse-agrumes), TFC (tonneau à huile), Forestry (pressoir), Productive Trees, Cuisine (presse).
- **Ce que font les mods** : Vinery écrase les pommes en 600 tics puis fait fermenter 800 tics dans la même machine
  (`vinery/.../VineryNeoForgeConfig.java:93-94`) ; le foulage aux pieds demande **12 sauts** pour un bac plein
  (`:100`), 6 raisins donnent 3 bouteilles (`GrapevinePotBlock.java:88-89`). Hearth & Harvest foule 4 pommes → 500 mB de
  cidre (`recipe/stomping/*.json`), Kaleidoscope 1 raisin → 125 mB. TFC presse 250 mB de pâte d'olive pour 50 mB d'huile
  à travers un filet, soit **20 %** (`BarrelRecipes.java:265`).
- **Dans la réalité** : 1 kg de pommes donne **0,65 à 0,75 L** de jus au pressoir ; 1 kg de raisin 0,65 à 0,70 L de moût ;
  1 kg d'olives 0,18 à 0,22 L d'huile ; 1 kg de graines de tournesol 0,40 à 0,45 L. Le rendement monte avec la pression
  (0,5 à 2 MPa) et le broyage préalable. Le marc garde 25 à 35 % de sa masse en eau.
- **Écart** : le rendement d'huile de TFC (20 %) est **juste** ; les autres travaillent par comptage d'objets. Aucun ne
  garde le marc ni ne tient compte de la pression.
- **Verdict** : **reprendre** les rendements de TFC et le foulage aux pieds (vrai geste) ; **refaire selon la loi** :
  le pressoir est une vis, une pression et un volume, et il laisse un marc.
- **Chez nous** : en partie. `shared/src/usa/machines.rs::RECETTES` a `PRESSE_POMMES` (pomme → cidre en 6 s, tournesol et
  arachide → huile) mais sans rendement massique ni marc, et le cidre **ne fermente pas**. Lots **RV39**, **RN56**.
- **À construire à l'atelier** : pressoir à vis : bâti chêne 1,0 × 0,6 × 1,6 m (**95 kg**), cage à douves Ø 400 ×
  500 mm (**14 kg**), vis en acier Ø 40 mm × 600 mm (**5,9 kg**), plateau de fonte Ø 380 mm (**12 kg**) ; bac à fouler
  en chêne 1,5 × 1,0 × 0,5 m → **110 kg** ; toiles de chanvre pour les gâteaux de marc → 0,5 kg.
- **Vrais gestes** : broyer les fruits, monter les couches (marc + toile), serrer la vis cran par cran, attendre que le
  jus coule, desserrer, retourner le marc, repasser.

<a id="a10"></a>

#### A10. Sucre, sirop et miel
- **Dans notre plan** : [MO76](09-cuisine-et-vivant.md#mo76), [RM34](../plan-realisme-astral/07-monde.md).
- **Mods** : TFC (canne → sucre), Firmalife (betterave → sucre), Create Café (sucre fondu), Extra Delight (évaporateur),
  Productive Bees, Hearth & Harvest (entaille d'arbre).
- **Ce que font les mods** : TFC fait 6 h de tonneau pour du sucre de canne (`BarrelRecipes.java:89`) ; Firmalife donne
  **3 sucres pour 5 betteraves** (`firmalife/.../recipe/vat/sugar.json`, 600 tics à 300 °C). L'évaporateur d'Extra
  Delight rend 1 sel pour 1 000 mB d'eau en 10 000 tics et ne marche que si la température du biome dépasse 0,05
  (`EvaporatorBlockEntity.java:244-246`). Hearth & Harvest entaille l'arbre : 50 % de chance de sève toutes les 2 s
  (`Config.java`, `farming.treeTapperBaseChance`).
- **Dans la réalité** : la canne contient 12 à 16 % de sucre, la betterave 16 à 18 % ; la sève d'érable titre 2 à 3 % de
  sucre et il faut en évaporer **environ 40 L pour 1 L de sirop** (règle des 86 : litres de sève = 86 ÷ °Brix). Évaporer
  40 L d'eau demande 40 × 2 257 kJ ≈ **90 MJ**, soit 5 à 6 kg de bois sec à 20 % de rendement. Le miel contient 17 à
  18 % d'eau et ne fermente plus en dessous.
- **Écart** : personne ne compte l'énergie d'évaporation, qui est justement le cœur du métier (sucrerie, saline, sirop).
- **Verdict** : **refaire selon la loi** (nous avons déjà la chaleur et l'eau) ; **reprendre** l'entaille saisonnière.
- **Chez nous** : en partie. `shared/src/usa/machines.rs` a un **évaporateur** (seau de sève → 2 sirops en 30 min, bon
  foyer 99 à 110 °C) et `server/src/verger.rs::entaille:73` entaille déjà les érables ; `RAYON_DE_MIEL` vaut 12 jours par
  cran (`shared/src/temps.rs`). Manque : la concentration en sucre, le bilan d'énergie, le sel marin (lot **RM34**).
- **À construire à l'atelier** : bassine d'évaporation en acier 1,2 × 0,6 × 0,25 m, tôle 2 mm (**28 kg**) sur un foyer
  maçonné ; seaux à sève en bois 10 L (**2,2 kg** pièce) ; chalumeaux en cuivre Ø 12 mm (**0,05 kg**) ;
  réfractomètre : non (hors époque) — on juge au fil et à la goutte.
- **Vrais gestes** : percer, poser le seau, ramasser chaque jour, verser dans la bassine, entretenir le feu des heures,
  écumer, juger la nappe, mettre en pot.

<a id="a11"></a>

#### A11. Chocolat, café, thé
- **Dans notre plan** : [MO76](09-cuisine-et-vivant.md#mo76).
- **Mods** : Create Café, Ratatouille, Firmalife, Kaleidoscope Cookery (théière), HerbalBrews, Create Confectionery.
- **Ce que font les mods** : Ratatouille torréfie la fève en 20 tics, la concasse en nibs (×2 + 50 %), moud les solides
  en poudre, coule le chocolat dans un **moule en tôle de fer** puis le refroidit et le démoule
  (`ratatouille/.../recipe/{threshing,milling,freezing,demolding}/*.json`). Create Café torréfie en 100 tics et infuse au
  mélangeur **chauffé** : feuille + 250 mB de lait + 250 mB de sucre fondu → 500 mB de thé (`recipe/mixing/*.json`).
  La théière de Kaleidoscope infuse 2 400 tics avec 12 doses (`TeapotRecipeSerializer.java:15-16`). HerbalBrews sèche les
  feuilles 900 tics et infuse 1 200 tics, avec une chaleur demandée par recette (0, 40 ou 75) et de l'eau (10 ou 20)
  (`herbalbrews/.../recipe/kettle_brewing/*.json`, `HerbalBrewsConfig:49-53`).
- **Dans la réalité** : le cacao se torréfie à **120 à 140 °C** pendant 20 à 40 min ; le beurre de cacao fond à 34 °C et
  le tempérage passe par 45 → 27 → 31 °C pour la forme V ; le chocolat noir est 50 à 70 % de pâte et beurre, le reste du
  sucre. Le café se torréfie à 200 à 230 °C en 10 à 15 min et perd 14 à 18 % de sa masse. Le thé noir s'infuse à 95 °C
  3 à 5 min, le thé vert à 70 à 80 °C 2 à 3 min (un thé vert à 100 °C devient amer).
- **Écart** : aucun mod ne tempère ni ne dose le sucre ; les températures d'infusion n'existent pas (HerbalBrews a une
  « chaleur » sans unité).
- **Verdict** : **refaire selon la loi** (température et temps donnent le goût et l'amertume) ; **reprendre** le moule et
  le démoulage, et la théière à doses.
- **Chez nous** : en partie, et c'est **faux**. `shared/src/suisse/cuisine.rs` fait torréfacteur 25 min → broyeur 8 s →
  conche 24 h et sort 2 chocolats **sans sucre ni beurre de cacao**. `INFUSION` vaut 40 min pour tout
  (`shared/src/temps.rs`) : ni température, ni sorte de thé. Lots **RV41** (plantes utiles, thé) et **RD17**.
- **À construire à l'atelier** : tambour de torréfaction en tôle d'acier 1,5 mm Ø 250 × 400 mm, à manivelle → **6 kg** ;
  conche : cuve en acier 20 L + rouleaux de granite (Ø 150 × 200 mm, **25 kg**) ; moules à tablette en fer-blanc
  200 × 100 × 10 mm → **0,3 kg** ; théière en terre 1 L → **0,8 kg** ; passoire en laiton → 0,1 kg.
- **Vrais gestes** : torréfier en écoutant le crépitement, vanner, concasser, vanner encore, broyer longtemps, tempérer
  en remuant sur le marbre, couler, tapoter, démouler.

<a id="a12"></a>

#### A12. Le froid et la glace
- **Dans notre plan** : [RV37](../plan-realisme-astral/06-vivant.md), [RN56](../plan-realisme-astral/04-machines.md),
  [MO52](06-grande-industrie.md#mo52).
- **Mods** : Extra Delight (glacière), Firmalife (cave à deux niveaux), Freeze-It and Heat-It, Create Frostworks,
  Spoiled, Quality Food.
- **Ce que font les mods** : Firmalife règle les **caves** à 0 °C et −12 °C selon l'étage
  (`firmalife/.../FLServerConfig.java:63-64`) avec un rayon de 15 blocs (`:68-69`) ; la glacière d'Extra Delight
  consomme un bloc de glace porteur d'un composant `CHILL` et remplit un bac d'égouttage de 1 000 mB
  (`ChillerBlockEntity.java:228-238`), la recette dure 400 tics. L'évaporateur refuse de travailler dans un biome froid.
- **Dans la réalité** : fondre 1 kg de glace absorbe **334 kJ** ; une glacière de 100 kg de glace tient donc 33 MJ, soit
  environ une semaine pour compenser 50 W de fuites. Sous de la paille sèche (λ ≈ 0,045 W/(m·K)) 30 cm d'épaisseur
  laissent passer 0,15 W/(m²·K) par degré ; c'est le principe de la glacière à fosse. La glace d'une mare se forme quand
  la température moyenne reste sous 0 °C assez longtemps (degrés-jours de gel).
- **Écart** : les mods posent une température par bloc, sans flux ni fonte. Firmalife a raison sur les deux paliers
  (cave fraîche, cave froide) ; le reste est arbitraire.
- **Verdict** : **refaire selon la loi** (nous avons déjà la chaleur, l'isolation et les lieux clos).
- **Chez nous** : prévu mais pas écrit. Lot **RV37** (garde-manger, glacière fosse + paille + glace, la fonte est
  marquée « source à trouver » — la réponse est les 334 kJ/kg ci-dessus et la conductivité de la paille), lot **RN56**
  (froid par machine), lot **RS24/RS25** (lieu clos, température d'un lieu).
- **À construire à l'atelier** : fosse 2 × 2 × 2 m doublée de planches, 40 cm de paille, trappe isolée ; 1 m³ de glace
  = **917 kg** ; glacière de table : caisse en chêne 600 × 400 × 400 mm doublée de liège 30 mm et de zinc 0,6 mm →
  **22 kg** vide ; pic à glace 0,4 kg ; scie à glace 1,2 m → 2,5 kg.
- **Vrais gestes** : scier la glace du lac en hiver, la transporter, la tasser dans la paille, fermer ; l'été, prendre
  un bloc, le casser, en garnir la glacière, vider l'eau de fonte.

<a id="a13"></a>

#### A13. Le plat libre, l'assiette et le goût
- **Dans notre plan** : [RV38](../plan-realisme-astral/06-vivant.md).
- **Mods** : Cuisine (Snownee), Cuisine Delight, Culinary Construct, Caupona, TFC, Kaleidoscope, Create: Food.
- **Ce que font les mods** :
  - **Cuisine** est le plus complet : un plat est une liste de `Ingredient` (matière + forme + traits + taille),
    plus des `Seasoning` (épices liquides ou sèches), construits dans le wok ingrédient par ingrédient ; les traits sont
    `CRISP, AROMATIC, GELATINOUS, STICKY, JUICY, REFRESHING` et les mauvais `OILY, PLAIN, UNDERCOOKED, OVERCOOKED`
    (`cuisine/.../api/IngredientTrait.java`) ; le joueur **nomme son plat** à la fin (`CuisineGUI.NAME_FOOD`) et gagne
    des points de savoir-faire (`CulinarySkillPoint.EXPERTISE/PROFICIENCY`). La taille du wok limite le nombre
    d'ingrédients, et un savoir-faire appris augmente cette limite de 33 % (`TileWok.java`).
  - **Culinary Construct** fait la même chose pour le sandwich : la valeur est la somme des ingrédients, le nom est
    composé, et un pain par tranche.
  - **Caupona** juge par la **densité** (ingrédients par part) et par le nombre de familles.
  - Les autres passent par une table de recettes fixes.
- **Dans la réalité** : un plat n'est rien d'autre que la somme pesée de ses ingrédients, moins l'eau évaporée, plus le
  sel, et la cuisson change les vitamines. Exemple mesurable : une soupe de 1 kg faite de 700 g d'eau, 200 g de légumes
  et 100 g de viande pèse 1 kg et porte exactement les nutriments de ces 300 g, diminués des pertes à la chaleur.
- **Écart** : les mods sauf Cuisine perdent l'information des ingrédients dès que le plat est fait.
- **Verdict** : **reprendre** Cuisine au complet (liste d'ingrédients, traits, épices, nom donné par le joueur) ;
  **écarter** les tables de recettes.
- **Chez nous** : très bien parti et inachevé. `science/src/vivant/aliment.rs::melange` fait déjà la somme pondérée, et
  `shared/src/aliments.rs` a 115 mets plus 47 mets japonais **écrits à la main** comme des mélanges figés ; les plats
  s'obtiennent aujourd'hui comme des **schémas de voxels à l'atelier** (`shared/src/modeles.rs::de`,
  `shared/data/schemas.bin`), ce qui est le contraire du geste de cuisine. Lot **RV38** : `Aliment::melange`, milieux,
  nom composé ; décision 6 déjà prise (toujours afficher le nom du plat).
- **À construire à l'atelier** : assiette en terre Ø 240 mm (**0,45 kg**), bol 400 mL (**0,3 kg**), plat de service en
  étain (**0,8 kg**), cuillère en bois (**0,04 kg**), salière et poivrier en terre (**0,15 kg**).
- **Vrais gestes** : dresser, goûter, saler, servir. Le nom du plat est donné par le joueur et retenu.

<a id="a14"></a>

#### A14. Le sel et les épices
- **Dans notre plan** : [RV39](../plan-realisme-astral/06-vivant.md), [RM34](../plan-realisme-astral/07-monde.md).
- **Mods** : Salt (mortuusars), Hearth & Harvest, TFC, Expanded Delight, Cuisine, SaltyMod, Create: The Salt.
- **Ce que font les mods** : Salt fait évaporer l'eau de mer et permet de **saler un aliment déjà fait** ; Hearth &
  Harvest donne +20 % de faim et −10 % de satiété à un aliment salé (`Config.java`, `salt.saltedHungerBonus` 0,2 et
  `saltedSaturationPenalty` 0,1), et pose un **bloc de sel à lécher** qui retient les bêtes dans un rayon de 12 blocs
  et les fait venir toutes les 8 min (`salt.saltAnimalRadius` 12, `saltLickInterval` 9 600 tics).
  TFC a un trait « salé » qui **double** la durée de conservation (0,5 sur la vitesse de décomposition,
  `ServerConfig.java:692`) et une saumure (×1). Expanded Delight met le sel en minerai.
- **Dans la réalité** : le sel abaisse l'activité de l'eau ; une saumure à 10 % de sel met l'a_w vers 0,93 et arrête la
  plupart des bactéries de pourriture ; la choucroute se fait à **2,25 à 2,5 % de sel** du poids du chou, à 21 à 24 °C,
  en 3 à 4 semaines (extensions Clemson, UNH, Penn State, Ohio State). L'eau de mer titre 35 g/L : 1 m³ d'eau de mer
  donne **35 kg** de sel, et il faut en évaporer 1 000 kg d'eau, soit 2 257 MJ au feu — d'où les marais salants au soleil.
  Le besoin humain est de l'ordre de 1,5 g de sodium par jour (≈ 3,8 g de sel), et l'OMS conseille moins de 5 g de sel.
- **Écart** : les mods traitent le sel comme un objet magique de conservation. Le lien sel → a_w → microbes n'existe nulle part.
- **Verdict** : **refaire selon la loi** : le sel est une matière qui change l'activité de l'eau, donc la vitesse des
  microbes (que notre noyau calcule déjà), et le goût ; **reprendre** la pierre à sel pour les bêtes (vrai et rare).
- **Chez nous** : **manque, et c'est grave**. `science/src/vivant/aliment.rs` a bien un champ `sel` mais il vaut **0 pour
  tous les aliments** ; `science/src/vivant/conserve.rs` a déjà `aw min 0,95` pour les bactéries et 0,80 pour les
  moisissures, donc tout est prêt pour que le sel serve. Lots **RV39** (ferments du sel), **RM34** (sel), **RV43**.
- **À construire à l'atelier** : marais salant (bassins d'argile 5 × 5 m, 10 cm d'eau) ; poêle à sel en tôle d'acier
  1 × 1 m, 2 mm (**16 kg**) ; jarre à saumure 30 L en terre (**12 kg**) ; pilon et mortier pour les épices.
- **Vrais gestes** : remplir les bassins, attendre le soleil, racler la croûte, rincer, sécher, broyer, peser au gramme.

### B. Les laitages

<a id="b1"></a>

#### B1. Traire, écrémer, baratter
- **Dans notre plan** : [MO76](09-cuisine-et-vivant.md#mo76), [RV43](../plan-realisme-astral/06-vivant.md).
- **Mods** : TFC, Meadow, Growthcraft, Cooking for Blockheads, Firmalife, Create Mechanical Cow.
- **Ce que font les mods** : TFC donne **1 seau par 24 h** à la vache et exige une familiarité de 0,3
  (`terrafirmacraft/.../DairyAnimal.java:52`, `ServerConfig.java:744`) ; la chèvre 1 seau par 72 h, la brebis de la laine
  par 96 h (`:747`, `:756`). Meadow remplit un bidon à lait tout seul : 2 % de chance par tic aléatoire si une vache est
  à moins de 3 blocs (`MeadowConfig:170-171`). Firmalife passe par une **centrifugeuse** pour la crème et fait le beurre
  avec 1 seau de crème + du sel (`firmalife/.../recipe/mixing_bowl/food/butter.json`).
  Cooking for Blockheads met une vache dans un bocal et en tire du lait à chaque tic
  (`CookingForBlockheadsConfig.java:15-19`) ; Create Mechanical Cow fait du lait à partir de rien.
- **Dans la réalité** : le lait de vache titre **3,5 à 4,2 % de matière grasse** ; on écrème vers 40 % pour baratter, et
  1 L de crème donne **300 à 400 g de beurre** à 10 à 15 °C en 15 à 60 min de barattage ; le beurre fait au moins 80 %
  de gras, le babeurre part (FAO, *Milk and dairy products in human nutrition* / manuel de petite laiterie,
  fao.org/4/t0045e/t0045e04.htm ; Agroscope pour les 10 à 15 °C).
- **Écart** : la vache en bocal et la vache mécanique **créent de la matière** : interdit chez nous. Le reste ignore la
  matière grasse, donc le beurre sort du lait entier sans écrémage.
- **Verdict** : **écarter** la vache en bocal et la vache mécanique ; **reprendre** la centrifugeuse (écrémeuse) et la
  familiarité avant la traite ; **refaire selon la loi** avec une vraie teneur en gras.
- **Chez nous** : en partie. `science/src/vivant/bete.rs` donne 32 L/j à la vache et 3,5 L/j à la chèvre,
  `server/src/etable.rs::traire:533` fait le geste. Mais le **séchoir** de `shared/src/usa/machines.rs` transforme
  « 1 seau de lait → 3 fromages en 10 jours » : c'est faux (ni caillage, ni présure, ni petit-lait).
  Manque : la matière grasse du lait, la crème, le babeurre. Lot **RV43** (élevage partout), **RD17**.
- **À construire à l'atelier** : seau de traite en bois cerclé 10 L (**2,4 kg**) ; écrémeuse à main : bol en fer-blanc
  Ø 300 mm + pile de disques + manivelle (**14 kg**) ; baratte à bâton en chêne 20 L (**8 kg**) ; baratte à manivelle
  30 L (**16 kg**) ; moule à beurre en hêtre 250 g (**0,3 kg**).
- **Vrais gestes** : s'approcher de la bête habituée, traire, filtrer au linge, laisser monter la crème 12 à 24 h au
  frais (ou écrémer), baratter jusqu'au grain, laver le beurre à l'eau froide, malaxer, saler, mouler.

<a id="b2"></a>

#### B2. Le fromage
- **Dans notre plan** : [MO76](09-cuisine-et-vivant.md#mo76).
- **Mods** : Growthcraft, TFC, Firmalife, Meadow, Brewin' and Chewin', Hearth & Harvest, Expanded Delight.
- **Ce que font les mods** : **Growthcraft** est le plus juste : cuve de mélange 4 000 mB de lait + 1 000 mB de présure +
  un ferment → lait cultivé, puis caillé avec du sel (1 200 tics, chaleur exigée), puis **presse à fromage** 6 000 tics,
  et une sorte différente par ajout (gorgonzola avec du raisin, asiago, etc.)
  (`growthcraft-1.20/.../recipe/{mixing_vat_fluid,mixing_vat_item,cheese_press}/*.json`) ; la présure elle-même se fait
  au chaudron à partir d'un champignon ou d'un estomac (`brew_kettle_rennet_from_brown_mushroom`, 600 tics).
  TFC : lait + 10 % de vinaigre → caillé en 12 h, puis 625 mB de caillé → 1 fromage en 24 h
  (`BarrelRecipes.java:165-169`). Firmalife affine 28 jours, millésime à 112 jours (`FLServerConfig.java:47-48`).
  Meadow presse 2 400 tics (`MeadowConfig:166`) et fait fondre une meule en 100 tics pour la fondue (`:167`).
  Brewin' and Chewin' fait mûrir la meule de 6,5 % par tic aléatoire en deux étapes (`UnripeCheeseWheelBlock.java:25`).
- **Dans la réalité** : on emprésure à **30 à 32 °C** (l'enzyme est optimale à 40 à 42 °C mais on travaille plus bas),
  à raison de **20 à 25 mL de présure à 1/10 000 pour 100 L** de lait ; le caillé est tranché, chauffé, égoutté, salé en
  saumure à 10 à 14 °C, puis affiné **au moins 15 jours à 10 à 16 °C sous 90 à 95 % d'humidité** ; une cave d'affinage
  tient 8 à 12 °C et 80 % d'humidité. Le rendement va de **10 à 28 kg de fromage pour 100 kg de lait** selon la sorte
  (FAO, fao.org/4/t0251e/T0251E13.htm et fao.org/4/t1265e/t1265e14.htm).
- **Écart** : Growthcraft est proche du vrai ; TFC remplace la présure par du vinaigre (acceptable : c'est un caillage
  acide, mais ça donne un autre fromage) ; Meadow presse en 2 min. Personne ne garde le **petit-lait** (80 à 90 % de la
  masse !), ce qui est la plus grosse erreur.
- **Verdict** : **reprendre** la chaîne de Growthcraft (présure → caillage → tranchage → pressage → saumure → cave) ;
  **refaire selon la loi** les températures, l'humidité et surtout la **masse** (petit-lait).
- **Chez nous** : **déjà bon**, à compléter. `shared/src/suisse/fromage.rs` fait présure → chaudron 2 h → presse 18 h →
  meule → cave, avec trois âges par sorte (14/25/45, 90/120/180, 150/270/420 jours) et `SEL_TIENT` 7 jours ;
  `server/src/fromage.rs` a `en_cave:78`, `affiner:135`, `frotter_au_sel:153`. Manque : le petit-lait, l'humidité de la
  cave, le rendement massique, et la présure comme vraie matière (estomac de veau ou chardon).
- **À construire à l'atelier** : chaudron de fromagerie en cuivre 50 L (**14 kg**) ; tranche-caillé (lyre) : cadre
  inox 400 × 300 mm + fils Ø 0,5 mm (**1,2 kg**) ; moule perforé Ø 200 × 150 mm en bois ou fer-blanc (**1,5 kg**) ;
  presse à levier : bâti chêne + levier 1,5 m + pierre de 20 kg (**45 kg**) ; claies d'affinage en épicéa (**3 kg**) ;
  brosse à croûte (**0,2 kg**).
- **Vrais gestes** : chauffer le lait à 32 °C, ajouter la présure, attendre la prise (30 à 45 min), trancher, brasser,
  chauffer, mouler, presser en serrant par crans, démouler, saler ou saumurer, retourner et frotter chaque semaine.

### C. Les ferments et l'alcool

<a id="c1"></a>

#### C1. Malter, brasser, fermenter
- **Dans notre plan** : [MO75](09-cuisine-et-vivant.md#mo75), [RV39](../plan-realisme-astral/06-vivant.md).
- **Mods** : Growthcraft, Brewin' and Chewin', Hearth & Harvest, TFC, Let's Do Brewery, Kaleidoscope Tavern, BrewEvolution.
- **Ce que font les mods** : **Growthcraft** distingue les **levures** (bayanus, lager, brewers, seishu), fait pousser un
  levain dans un **bocal à culture** (4 800 tics avec chaleur, puis 1 200 tics pour en refaire)
  (`recipe/culture_jar_starter_recipe/*.json`), **torréfie le grain** par niveaux 3 et 4 pour l'ambré et l'ambré foncé
  (`recipe/roaster_recipe/*.json`), brasse au chaudron avec ou sans couvercle et avec chaleur exigée (100 à 600 tics),
  puis fermente 3 600 tics en fût avec la levure voulue. C'est le seul mod qui sépare moût, levure et fermentation.
  TFC met tout dans un tonneau : 500 mB d'eau + 1 objet = n'importe quel alcool en **60 h**
  (`BarrelRecipes.java:318`) — bière d'orge, cidre de pomme, « vodka » de patate, « whisky » de farine : **sans
  distillation**. Brewin' and Chewin' lit la température comme le **nombre de blocs chauds moins les blocs froids** dans
  un rayon de 2, de 1 à 5 (`KegBlockEntity.java:67-72`, seuils 2/1/1/2 dans `BnCConfiguration.java:99-100`).
  Hearth & Harvest : 2 blés + houblon + 250 mB d'eau → 250 mB de bière en 1 200 tics.
- **Dans la réalité** : la fermentation alcoolique est C6H12O6 → 2 C2H5OH + 2 CO2 ; le rendement théorique est 51,1 % en
  masse, **0,47 à 0,48 en pratique**. Une bière part d'un moût à 10 à 14 °Plato (100 à 140 g de sucre par litre) et
  fermente 7 à 14 jours à 18 à 22 °C (ale) ou 2 à 4 semaines à 8 à 12 °C (lager). Un vin part de 180 à 240 g/L de sucre
  et donne 11 à 14 % vol en 7 à 21 jours. Le maltage réel est : trempage 2 à 3 jours, germination 4 à 6 jours à 15 à
  18 °C, touraillage 20 à 30 h jusqu'à 80 à 85 °C (pâle) ou 100 à 105 °C (ambré) — **valeurs que je n'ai pas pu sourcer
  par un lien pendant cette étude, voir partie 5**.
- **Écart** : TFC fait un alcool en 60 h sans sucre ni levure ; la température de B&C n'a pas d'unité. Growthcraft est
  juste dans l'enchaînement, faux dans les durées (3 min au lieu de 10 jours).
- **Verdict** : **reprendre** l'enchaînement de Growthcraft (levain, touraille, brassin, fermentation) ; **écarter** le
  tonneau universel de TFC ; **refaire selon la loi** : notre `Cuve` calcule déjà la bonne chimie.
- **Chez nous** : le noyau est **prêt et inutilisé**. `science/src/vivant/conserve.rs::Cuve::fermenter` fait 2 g/L/h à
  20 °C, ×2 par 10 °C, rendement **0,47** (la vraie valeur), arrêt vers 15°, plage 4 à 40 °C, `DEGRE` 7,89 g/L ; mais la
  `Cuve` **n'est posée nulle part dans le monde** et le cidre de `shared/src/usa/machines.rs` sort du pressoir déjà fait.
  Lot **RV39** (`Cuve` dans une vraie jarre). Manque : le maltage, le houblon (absent des 34 cultures de
  `science/src/vivant/cultures.rs`), les levures.
- **À construire à l'atelier** : cuve de trempage 100 L en chêne (**28 kg**) ; aire de germination (dalle de pierre
  2 × 2 m) ; touraille : caisse en briques avec grille en tôle perforée 1 × 1 m (**120 kg**) ; chaudron de brassage
  80 L en cuivre (**19 kg**) ; cuve de fermentation 100 L en chêne avec bonde (**30 kg**) ; barboteur en verre
  (**0,2 kg**) ; barrique de 225 L en chêne (**45 kg** vide).
- **Vrais gestes** : tremper l'orge, l'étaler et la retourner chaque jour, la sécher sur la touraille, la concasser,
  l'empâter à 65 °C, filtrer, faire bouillir avec le houblon, refroidir, ensemencer, attendre des jours, soutirer.

<a id="c2"></a>

#### C2. Vin, cidre et vieillissement
- **Dans notre plan** : [MO75](09-cuisine-et-vivant.md#mo75), [RV39](../plan-realisme-astral/06-vivant.md).
- **Mods** : Vinery, Vintner, Hearth & Harvest, Kaleidoscope Tavern, Firmalife, TFC.
- **Ce que font les mods** : Vinery compte l'âge en **années de 24 jours** (`VineryNeoForgeConfig.java:109`), donne
  +1 niveau d'effet tous les 6 ans jusqu'à +5 (`:110-111`) et vieillit **1,5 fois plus vite sans lumière du ciel**
  (cave, `:108`) ; la cuve tient 100 unités et une bouteille en prend 25 (`:91-92`).
  Firmalife garde dans la bouteille la **date de fabrication, la date d'ouverture, l'étiquette, le climat de Köppen et
  le sol** (`firmalife/.../wine/WineComponent.java`) : c'est le vrai terroir. Kaleidoscope Tavern fait 24 vins et
  eaux-de-vie au fût (2 400 tics chacun) à partir de jus de raisin, dont un « brandy » sans alambic.
- **Dans la réalité** : le vin vieillit par oxydation lente à travers le bois (un fût de 225 L laisse passer ≈ 20 à
  30 mg d'O2 par litre et par an) ; une cave tient 10 à 14 °C et 70 à 80 % d'humidité ; l'évaporation (« la part des
  anges ») est de 2 à 5 % par an. Le cidre fermente 4 à 6 semaines à 12 à 18 °C.
- **Écart** : l'âge donne un « niveau d'effet » magique au lieu d'un goût ; personne n'oxyde ni ne perd de volume.
- **Verdict** : **reprendre** le terroir de Firmalife (date, lieu, sol, climat gardés dans l'objet) et la cave qui
  vieillit mieux ; **écarter** les effets de potion liés à l'âge.
- **Chez nous** : manque. Notre `Cuve` ne vieillit pas et aucune bouteille ne garde son lieu. Lots **RV39**, **RT33**
  (temps vécu par un objet).
- **À construire à l'atelier** : barrique 225 L (**45 kg**), bonde de verre, siphon de soutirage en cuivre
  (**0,6 kg**), bouteilles de verre 0,75 L (**0,5 kg** pièce), bouchons de liège, cave creusée (lot RS24).
- **Vrais gestes** : fouler, cuver, presser, soutirer de fût en fût chaque année, ouiller (remettre à niveau),
  embouteiller, coucher les bouteilles.

<a id="c3"></a>

#### C3. Vinaigre, saumure et légumes fermentés
- **Dans notre plan** : [MO75](09-cuisine-et-vivant.md#mo75), [RV39](../plan-realisme-astral/06-vivant.md).
- **Mods** : TFC, Vintage Delight, Extra Delight, Quality Food, Create: Pickled.
- **Ce que font les mods** : TFC fait le vinaigre avec un fruit et de l'alcool en **6 h** (`BarrelRecipes.java:114`),
  la saumure en 3 h puis les cornichons en 3 h de plus (`:142`). Vintage Delight pousse très loin la durée :
  cornichons 5 000 tics, **œuf de cent ans 216 000 tics** (3 h réelles) avec sel et charbon
  (`vintagedelight/.../recipe/fermenting/*.json`). Extra Delight a une **cuve à étapes** : chaque étape a son
  ingrédient, son temps et exige ou non le couvercle (`recipe/vat/*.json`, jusqu'à 336 000 tics pour le nuoc-mâm).
- **Dans la réalité** : le vinaigre se fait par des bactéries acétiques **qui ont besoin d'air**, à 25 à 30 °C ; 1 % vol
  d'alcool donne environ 1 % d'acide acétique, et un vinaigre de table titre 5 à 8 %. La lacto-fermentation des légumes
  se fait **sans air**, à 2,25 à 2,5 % de sel et 21 à 24 °C, en 3 à 4 semaines, et s'arrête quand le pH passe sous 4,0
  (extensions Clemson / UNH / Penn State / Ohio State). La limite entre aliment acide et peu acide est **pH 4,6**
  (NCHFP, nchfp.uga.edu/how/can/general-information/ensuring-safe-canned-foods/).
- **Écart** : les mods ne distinguent pas « avec air » et « sans air », ce qui est pourtant la seule différence entre un
  vinaigre et une choucroute. Les durées sont 100 à 1 000 fois trop courtes.
- **Verdict** : **refaire selon la loi** ; **reprendre** la cuve à étapes d'Extra Delight (avec ou sans couvercle : c'est
  exactement la présence d'air) et les durées longues de Vintage Delight.
- **Chez nous** : en partie. `conserve.rs` connaît déjà l'air pour les moisissures (`MOISISSURES.air`) et le pH minimal
  des bactéries (4,5), mais **aucune bactérie lactique ni acétique** n'existe. Lot **RV39** (ferments du sel, durées
  « source à trouver » : la réponse est ci-dessus), lot **RV48** (bocal).
- **À construire à l'atelier** : jarre à choucroute 20 L en grès avec gouttière et pierres de charge (**18 kg**) ;
  vinaigrier en chêne 10 L avec bonde haute (**4 kg**) ; pilon à chou (**1,1 kg**) ; linge et planchette de charge.
- **Vrais gestes** : trancher le chou, le peser, peser le sel (2,3 %), tasser jusqu'à ce que le jus couvre, charger,
  fermer à l'eau, attendre des semaines, goûter, descendre à la cave.

### D. Conserver

<a id="d1"></a>

#### D1. Péremption et fraîcheur
- **Dans notre plan** : [RV37](../plan-realisme-astral/06-vivant.md), [RV48](../plan-realisme-astral/06-vivant.md).
- **Mods** : TFC, Spoiled, SpoiledZ, FoodFunk, Quality Food, Firmalife, Decay (CF), Hearth & Harvest.
- **Ce que font les mods** : TFC donne à chaque aliment une durée de vie = **22 jours ÷ coefficient** (`FoodCapability.java:387`) :
  bœuf 2 → 11 j, poulet 3 → 7,3 j, grain de blé 0,25 → 88 j, pomme de terre 0,666 → 33 j, fromage 0,3 → 73 j,
  baies 4,9 → 4,5 j, confiture scellée 0,1 → **220 j**, ouverte 5 → 4,4 j (`src/data/.../BuiltinFoods.java:97-232`).
  Les traits multiplient : salé 0,5, saumuré 1, vinaigré 0,1, en bocal **0** (jamais perdu), séché (Firmalife) 0,5,
  fumé 0,7, fumé rance 2,0, en cave 0,25 à 0,4, fermenté 0,25 (`ServerConfig.java:692-701`,
  `firmalife/.../FLFoodTraits.java`). **La température n'a aucun effet dans TFC de base** : c'est son grand trou.
  Spoiled fait pourrir dans les coffres et ralentit au froid. Quality Food note la qualité selon la fraîcheur restante.
- **Réalité** : la vitesse de pourriture suit la loi d'Arrhenius ; la règle pratique est un **Q10 de 2 à 3** (la durée
  double quand on descend de 10 °C). Le lait cru tient 2 à 3 h à 30 °C, 1 à 2 jours à 4 °C. La limite entre acide et peu
  acide est pH 4,6 et la stérilisation se fait à 116 à 121 °C (NCHFP, lien plus haut).
- **Écart / verdict** : les coefficients de TFC sont bien classés (grain ≫ fromage ≫ viande ≫ baies) mais indépendants de
  la température : **refaire selon la loi**, **reprendre** la liste des traits (salé, fumé, séché, en cave, en bocal).
- **Chez nous** : **déjà fait et meilleur**. `shared/src/aliments.rs::duree(id,t)` applique un **Q10 de 2,5** à une liste
  `VIVANTS` (pomme 30 j, baie 4 j, légume 8 j, courge 90 j, œuf 25 j à 20 °C) et `server/src/vivres.rs`
  (`gater:37`, `fraicheur:62`, `tick_vivres:84`) fait tourner le tout ; `science/src/vivant/conserve.rs` modélise même
  bactéries et moisissures (plages −7 à 40 °C, a_w 0,95 / 0,80, pH 4,5). Manque : le lien entre `Denree` et les traits
  (salé, fumé, sous vide), et `chauffee` qui vaut **toujours −6 log** quelle que soit la cuisson. Lots **RV37**, **RV48**.

<a id="d2"></a>

#### D2. Sécher, fumer, saler, mettre en bocal
- **Dans notre plan** : [RV39](../plan-realisme-astral/06-vivant.md), [RV48](../plan-realisme-astral/06-vivant.md).
- **Mods** : Firmalife, Farm & Charm, Extra Delight, TFC, Hearth & Harvest, Quality Food, Culinary Construct.
- **Ce que font les mods** : Firmalife sèche en **12 000 tics** (½ jour), 1 000 au soleil, fume en 8 000 tics et la fumée monte jusqu'à
  6 blocs au-dessus du feu (`FLServerConfig.java:49-52`) ; la viande doit être **saumurée avant d'être fumée**
  (`recipe/smoking/smoke_meats.json`) — règle juste. Extra Delight sèche en 1 000 tics sur une claie à 8 cases.
  Farm & Charm sèche 19 denrées sans durée lisible dans la recette (la machine fixe le temps).
  TFC conserve à jamais ce qui est en bocal (trait `canned` = 0).
- **Réalité** : on sèche la viande à 60 à 70 °C (ou au vent sec) jusqu'à perdre 50 à 65 % de sa masse, ce qui met l'a_w
  sous 0,85 ; le fumage à froid se fait à 20 à 30 °C pendant 6 à 48 h, à chaud à 60 à 80 °C. En conserve, un aliment peu
  acide demande **116 à 121 °C (10 à 15 psi) pendant 20 à 100 min** ; au bain-marie bouillant il faudrait 7 à 11 h, ce
  qui explique pourquoi on ne met pas les légumes en bocal sans autoclave (NCHFP).
- **Écart / verdict** : les durées sont 50 à 200 fois trop courtes et la perte de masse n'existe pas.
  **Reprendre** la règle « saumurer avant de fumer », la hauteur de la fumée et le bocal ; **refaire selon la loi**.
- **Chez nous** : en partie. `shared/src/usa/machines.rs` a fumoir (3 à 12 h), séchoir (viande 5 j), et
  `seche(t,humide,vent,soleil,pluie)` ; `shared/src/suisse/cuisine.rs` sèche la viande des Grisons en 70 jours.
  Manque : la perte de masse, l'a_w, l'autoclave. Lots **RV39** (claie), **RV48** (bocal, D/z), **RS27**.
- **Atelier** : claie de séchage cadre pin 1 × 0,6 m + toile de lin (**2,0 kg**) ; fumoir : armoire en planches
  0,8 × 0,6 × 1,8 m avec conduit enterré de 3 m (**95 kg**) ; jarre à salaison 50 L en grès (**26 kg**) ;
  bocaux de verre 1 L à joint de caoutchouc (**0,6 kg**) ; autoclave en acier 25 L, paroi 4 mm, soupape (**22 kg**).

### E. Nourrir le corps : nutriments, satiété, variété

<a id="e1"></a>

#### E1. Familles d'aliments et variété
- **Dans notre plan** : [RD17](../plan-realisme-astral/06-vivant.md).
- **Mods** : TFC, Diet, Nutrition, NutritionZ, Dynamic Nutrition, Spice of Life (Carrot/Onion/Potato), Hunger Overhaul,
  AppleSkin, AppleCore, Metabolism, Calories.
- **Ce que font les mods** : TFC tient **5 familles** (céréales, fruits, légumes, protéines, laitages) moyennées sur les **80 derniers
  points de faim**, soit 20 repas (`ServerConfig.java:664-666`) ; une bonne nutrition multiplie la vie par 0,2 à 3,0
  (`:679-685`), on commence à 0,5 partout et 0 en laitage. La barre de faim se vide en **2,5 jours**
  (`PlayerInfo.java:67`). **Diet** range chaque aliment dans des groupes et donne un bonus par groupe au-dessus d'un
  seuil. **Spice of Life (Carrot)** retire de la valeur à un aliment déjà mangé récemment (d'où 100 M de
  téléchargements) : c'est la variété forcée. AppleSkin ne fait qu'**afficher** la satiété cachée de Minecraft.
- **Réalité** : les apports de référence sont en grammes et en milligrammes, pas en familles : 2 000 à 2 500 kcal/j,
  0,83 g de protéines par kg de poids, 25 g de fibres, vitamine C 80 à 110 mg, fer 11 à 16 mg, sodium < 2 g
  (tables Ciqual/ANSES et OMS). Une carence met des semaines à apparaître : le scorbut vient après 1 à 3 mois sans
  vitamine C, ce que notre noyau modélise déjà par une réserve.
- **Écart / verdict** : les mods comptent des « points de faim » sans énergie ni masse. **Écarter** les familles en
  pourcentage ; **reprendre** l'idée de la variété (réelle : une monodiète manque toujours de quelque chose) et
  l'affichage d'AppleSkin ; **refaire selon la loi** avec nos grammes.
- **Chez nous** : **déjà meilleur que tous les mods**. `science/src/vivant/aliment.rs` porte eau, protéine, graisse,
  sucre, alcool, sel, 8 vitamines, poison, digestibilité, goût, avec 16,74 / 37,66 / 29,29 kJ/g et des réserves par
  vitamine (C 45 mg et 60 j de réserve, A 400 j, B12 900 j, fer 300 j) ; `science/src/vivant/corps.rs` fait le
  métabolisme (MET 1 au repos, 3,5 à la marche, 9 à la course). Manque : le **sel partout à 0**, les fibres, et
  l'affichage. Lots **RD17**, **RV49**.
- **Atelier** : balance à fléau (plateaux en laiton Ø 150 mm, jeu de poids 1 g à 1 kg, **2,8 kg**) — sans elle, rien
  ne se pèse ; carnet et crayon pour le panneau Santé.

<a id="e2"></a>

#### E2. Boire
- **Dans notre plan** : [RV31](../plan-realisme-astral/06-vivant.md), [MO54](06-grande-industrie.md#mo54).
- **Mods** : Tough As Nails, Thirst Was Taken, Dehydration, SimpleDifficulty, TFC, Homeostatic, Slurp.
- **Ce que font les mods** : TAN tient la soif en **20 crans** avec une saturation cachée et un épuisement, laisse **boire à la main**
  (`ThirstConfig.java`, `handDrinkingThirst`), empêche de courir et de se soigner sous un seuil.
  TFC : la soif baisse de 5/100 par point de faim consommé, et **monte de 0 à +40 % entre 22 et 34 °C**
  (`PlayerInfo.java:69,159`) ; l'eau salée rend −1 (`BuiltinDrinkables.java:40`), l'alcool +5 avec 4 000 tics d'ivresse,
  le lait +10 et un point de laitage ; sous 20 de soif on ralentit, à 0 on perd de la vie ; la cruche casse dans 2 % des
  cas (`ServerConfig.java:598`), la bouteille de verre dans 0,5 à 4 %.
- **Réalité** : un adulte perd 2 à 3 L d'eau par jour au repos et jusqu'à 1 à 1,5 L **par heure** en travail à la
  chaleur ; la mort survient après 3 à 5 jours sans boire. L'eau de mer (35 g/L de sel) déshydrate. Pour rendre une eau
  sûre : **ébullition 1 min, 3 min au-dessus de 2 000 m** (CDC, cdc.gov/healthywater) ; sinon 8 gouttes d'eau de Javel à
  5 à 9 % par gallon (≈ 2 gouttes/L) et 30 min d'attente.
- **Écart / verdict** : la soif en crans est grossière mais le **lien chaleur → soif** de TFC est juste.
  **Reprendre** boire à la main, la casse des récipients et l'effet de la chaleur ; **refaire selon la loi** en litres.
- **Chez nous** : en partie. `corps.rs` tue à −17 % d'eau et `server/src/organisme.rs` a `boire:84` et
  `boire_a_meme:380` ; `docs/plan-realisme.md` fixe le seau à 10 L. Lot **RV31** (sortes d'eau, gourde, bouillir en
  écorce ou pot de terre) : la durée d'ébullition manquante est **1 min (3 min en altitude)**.
- **Atelier** : gourde en cuir 1 L (**0,3 kg** vide) ; cruche en terre 2 L (**1,1 kg**) ; seau en bois cerclé 10 L
  (**2,4 kg**) ; filtre à sable et charbon (tonnelet 30 L, **12 kg**) ; chaudron pour bouillir (voir A2).

### F. Les cultures

<a id="f1"></a>

#### F1. Saisons et climat d'une plante
- **Dans notre plan** : [RV30](../plan-realisme-astral/06-vivant.md), [MO78](09-cuisine-et-vivant.md#mo78).
- **Mods** : Serene Seasons, Ecliptic Seasons, TFC, Firmalife, Crops Love Rain, Farming in Rain, Cold Sweat (cultures).
- **Ce que font les mods** : Serene Seasons découpe l'année en **12 sous-saisons de 8 jours** (96 jours)
  (`sereneseasons/.../SeasonsConfig.java:109-110`) et donne à chacune une température et une pluie : hiver offset
  −0,8 et pluie toutes les 12 000 à 36 000 tics, été 25,0 et 12 000 à 96 000, printemps 6,25 à 12,5 (`:36-48`) ;
  hors saison la culture **pousse lentement, ne pousse pas ou meurt** au choix
  (`FertilityConfig.java:26`), et sous le niveau 48 la terre n'est plus fertile (`:27`).
  TFC va plus loin : chaque culture a une plage d'**hydratation** et de température — blé 15 à 85 % et −7 à 22 °C,
  riz 35 à 100 % et 8 à 31 °C, maïs −7 à 27 °C, canne 16 à 31 °C, colza −30 à 6 °C, olivier 0,8 à 24,2 °C, cerisier
  −6,4 à 15,2 °C (`terrafirmacraft/src/data/.../BuiltinClimateRanges.java`) ; la plante meurt si elle sort de sa plage.
- **Réalité** : une culture se décrit par ses **degrés-jours** et son coefficient cultural Kc (FAO-56) : blé d'hiver
  Kc 0,7 / 1,15 / 0,25 à 0,4 ; maïs grain 0,3 / 1,20 / 0,60 à 0,35 ; tomate 0,6 / 1,15 / 0,70 à 0,90 ; pomme de terre
  0,5 / 1,15 / 0,75 (fao.org/4/x0490e/x0490e0b.htm). Le besoin en eau est ETc = Kc × ET0.
- **Écart / verdict** : les plages de TFC sont du bon travail et vont dans notre sens ; les sous-saisons fixes de Serene
  Seasons sont un calendrier, pas un climat. **Reprendre** les plages par espèce ; **refaire selon la loi** le reste.
- **Chez nous** : **déjà fait**. `science/src/vivant/cultures.rs` tient 34 cultures avec degrés-jours, et
  `science/src/vivant/ciel.rs` calcule ET0 par FAO-56 ; `server/src/croissance.rs::tick_farmland` et
  `server/src/terroir.rs::tick_vivant:333` font pousser. Lot **RV30** (saison) prévu. Manque dans la liste : **houblon,
  avoine, colza, pois, lentille, sorgho, mil, olivier, café, ail, chanvre** (le chanvre est prévu en **RV41**).

<a id="f2"></a>

#### F2. Sol : azote, phosphore, potasse, rotation
- **Dans notre plan** : [RV40](../plan-realisme-astral/06-vivant.md), [RV42](../plan-realisme-astral/06-vivant.md).
- **Mods** : TFC, Firmalife, AgriCraft, Grounded, Farm & Charm, Manure, Ratatouille (tour à compost), Farmer's Delight.
- **Ce que font les mods** : TFC est le seul à tenir trois nutriments par case et à les faire **prendre ou rendre** par
  culture : blé (+1 N, −0,3 P, −0,3 K), arachide (−0,9 N, +0,5 P, +0,5 K), colza (−0,3 ; −0,6 ; −1), pomme de terre
  (+0,4 ; +0,2 ; +0,6), luzerne (−0,8 ; −0,5 ; −0,6) (`terrafirmacraft/.../Crop.java:39-69`) ; la croissance prend
  24 jours, les nutriments se reconstituent sur 12 jours, le rendement va de 0,2 à 1 et la plante meurt 2 cycles après
  maturité (`CropHelpers.java:41-49`) ; le sol donne un bonus de 0,8 à 1,2. Les engrais : sylvinite K 0,5 ; cendre
  P 0,1 et K 0,2 ; guano 0,4/0,5/0,1 ; salpêtre 0,1/0/0,4 ; poudre d'os P 0,1 ; compost N 0,2 et K 0,2
  (`BuiltinFertilizers.java:35-41`), composteur 10 jours. Farmer's Delight composte par chance : 2 % par voisin
  activateur + 5 % (10 % à la lumière) + 10 % avec de l'eau, en 8 étapes (`OrganicCompostBlock.java`).
- **Réalité** : les exportations se comptent par tonne de récolte : blé ≈ **6,5 kg de P2O5 et 5,5 kg de K2O par tonne de
  grain** (10,5 kg K2O si la paille part aussi ; tables PDA/AHDB, pda.org.uk) et **≈ 25 kg d'azote par tonne** de grain
  à 15 % de protéines (FAO). Un fumier de bovin à 25 % de matière sèche apporte **6,0 kg N, 3,2 kg P2O5 et 9,4 kg K2O
  par tonne** (AHDB RB209, section 2) ; la cendre de bois titre 4 à 7 % de K, 0,5 à 2 % de P, 20 à 50 % de Ca, et vaut
  45 à 50 % de la chaux (extensions UMaine, UNH, Wisconsin, Iowa State). Le compost chauffe à 55 à 71 °C avec un rapport
  C/N de 25 à 30 et 50 à 60 % d'humidité (Cornell, compost.css.cornell.edu). Le blé sur blé perd **10 à 15 %**, et le
  piétin-échaudage coûte 5 à 20 % (AHDB).
- **Écart / verdict** : TFC invente des cultures qui **rendent** du phosphore et de la potasse, ce qui est faux (seules
  les légumineuses fixent l'azote). **Reprendre** le principe des trois nutriments par case et les engrais ;
  **refaire selon la loi** avec les vraies exportations et le vrai fumier.
- **Chez nous** : **déjà fait**. `science/src/vivant/sol.rs` tient eau, réserve NPK, humus (RothC), pH et 6 textures,
  avec `FUMIER` et `apporter` ; `server/src/terroir.rs::engrais_vivant:467` et `farm.rs::compost_to:67` existent.
  Lot **RV40** (os, cendre, chaux, compost, fumier — « teneurs à trouver » : voir les chiffres ci-dessus) et lot
  **RV42** (maladies et ravageurs, rotation). Manque : la pénalité de monoculture et le `calcaire` inutilisé.
- **Atelier** : fourche à fumier (**1,6 kg**), brouette 120 kg déjà prévue (lot RV/portage), tas de compost (3 × 3 m,
  planches), tamis à compost (**1,4 kg**), semoir à main (**2,5 kg**), râteau, houe, charrue (lot **RV45**).

<a id="f3"></a>

#### F3. Graines, croisement, greffe, treillis
- **Dans notre plan** : [MO78](09-cuisine-et-vivant.md#mo78), [RV41](../plan-realisme-astral/06-vivant.md),
  [RV42](../plan-realisme-astral/06-vivant.md).
- **Mods** : AgriCraft, Forestry, Productive Trees, Dynamic Trees, Hearth & Harvest (treillis), Vinery, Cuisine.
- **Ce que font les mods** : **AgriCraft** donne à chaque graine un **génome de paires d'allèles** sur 6 caractères :
  gain, croissance, force, résistance, fertilité, mutativité (`AgriStatRegistry.java`, bornes dans la configuration) ;
  le croisement prend un allèle au hasard chez chaque parent et peut muter (`AgriCrossBreedEngine.java:114-120`), la
  réussite se tire sur la fertilité (`random.nextInt(fertility.getMax()) < fertility`, `:107`), et il faut deux
  **bâtons de culture** voisins. Les mauvaises herbes envahissent et tuent la plante si on ne sarcle pas
  (`AgriCraftConfig`, `Mature weeds kill plants`). Hearth & Harvest monte la vigne sur un **treillis** et exige de la
  terre labourée sous le pied (`Config.java`, `farming.grapeRequireFarmland`).
- **Réalité** : c'est du **Mendel** : deux allèles par gène, un pris au hasard chez chaque parent, dominance ; le gain
  par sélection vaut R = h² × S (réponse = héritabilité × différentiel de sélection). La greffe réunit un porte-greffe
  et un greffon d'espèces compatibles : c'est le seul moyen de garder un cultivar (un pépin de pomme ne redonne pas la
  même pomme).
- **Écart / verdict** : AgriCraft est **juste sur le fond** ; la mutativité (un caractère qui fait muter) est inventée.
  **Reprendre** le génome, le croisement par voisinage, le sarclage ; **écarter** la mutativité ; **ajouter la greffe**,
  qu'aucun mod lu ne fait vraiment.
- **Chez nous** : en partie. `science/src/vivant/heredite.rs` fait déjà Mendel et l'équation du sélectionneur ;
  `server/src/verger.rs` (`cueille:24`, `fruit_noue:181`) tient le verger. Manque : le greffage, les mauvaises herbes,
  le treillis. Lots **RV41**, **RV42**.
- **Atelier** : greffoir (lame acier 90 × 20 × 2 mm, **0,07 kg**), raphia et mastic, treillis en perches de châtaignier
  2 × 2 m (**9 kg**), sachets de semences étiquetés, serre froide (châssis bois + verre 2 × 1 m, **35 kg**).

### G. Les bêtes

<a id="g1"></a>

#### G1. Familiarité, faim, soif, reproduction
- **Dans notre plan** : [RV43](../plan-realisme-astral/06-vivant.md).
- **Mods** : TFC, Animania, Farm & Charm, Hearth & Harvest, Overhauled Livestock, Hatchery, Manure.
- **Ce que font les mods** : TFC mesure une **familiarité** : +0,06 par repas donné à la main
  (`TFCAnimalProperties.java:189`), −0,02 par jour après 2 jours sans soin (`:112`), plus de perte au-dessus de 0,3
  (`ServerConfig.java:774`), plafond 0,35 pour un adulte, saillie possible au-dessus de 0,3, un jour de repos entre
  deux ; le mâle s'use de +5 utilisations par saillie (`:298`) et meurt de vieillesse 1 à 5 jours après son quota.
  Par espèce (jours pour être adulte / utilisations / gestation / petits) : cochon 80/60/19 j/10, cheval 80/60/19 j/1,
  vache 192/128/58 j/2 avec 1 seau de lait par 24 h, chèvre 96/60/32 j/2, brebis 56/60/32 j/2, poule 24/100 avec un œuf
  par 30 h et 8 jours de couvaison, canard 32, caille 22, yack 180, alpaga 98 (`ServerConfig.java:720-765`).
  **Animania** (le plus fin pour le soin) : un repas toutes les **12 000 tics**, de l'eau toutes les 12 000, du jeu
  toutes les 12 000, ponte toutes les 2 000, plume toutes les 12 000, gestation 20 000, laine 8 000, dégâts de famine
  toutes les 400, pierre à sel toutes les 8 000 pour 200 usages ; les bêtes **jamais approchées ne mangent ni ne se
  reproduisent** (`requireAnimalInteractionForAI`), pas de reproduction au-delà de 15 bêtes dans 30 blocs, 10 % de
  chance de portée multiple, et une chance de perdre le petit si la mère a faim et soif
  (`animaniamod/.../config/CommonConfig.java:85-125`).
  Farm & Charm : mangeoire et abreuvoir, les bêtes viennent de 8 blocs (`FarmAndCharmConfig:255`), poulailler 3 poules
  et 9 œufs (`:261-262`). Hearth & Harvest limite la reproduction à 16 bêtes dans 10 blocs et laisse des **bouses** au
  sol qui durent 600 s.
- **Réalité** : vache — gestation **283 jours**, premier vêlage vers 24 mois, lactation 305 jours, 25 à 40 L/j, et elle
  boit **68 à 155 L par jour** en lactation ; brebis gestation 147 j ; truie 114 j ; poule pondeuse ≈ 300 œufs par an et
  21 jours de couvaison. Boisson : cheval ≈ 45 L/j, brebis 4 à 10,5 L/j, truie allaitante 18 à 23 L/j, poule ≈ 0,25 L/j
  (DAERA et Ontario, ontario.ca/page/water-requirements-livestock). Force de trait : bœuf 10 à 12 % du poids vif,
  cheval et âne 12 à 14 % (FAO, fao.org/4/W0613T/w0613T0g.htm).
- **Écart / verdict** : les durées sont 5 à 20 fois trop courtes, mais **l'idée d'Animania est la bonne** : une bête a
  faim, soif, besoin de compagnie et de soin, et ne se reproduit pas si elle est mal tenue. **Reprendre** la familiarité
  de TFC, les besoins d'Animania, la mangeoire et l'abreuvoir, la pierre à sel, le plafond de densité ;
  **refaire selon la loi** les durées (nous sommes en temps réel).
- **Chez nous** : en partie. `science/src/vivant/bete.rs` a 8 espèces avec Kleiber, Gompertz et la courbe de Wood, les
  fourrages (herbe, foin, paille, ensilage, tourteau) et `vivre`, `carcasse`, `saillir`, `mettre_bas` ;
  `server/src/etable.rs` fait `nourrir_la_bete:465`, `traire:533`, `tondre:560`, `saillie:513`, `fumer_autour:377`.
  **Manque : l'eau que boivent les bêtes** (lot **RV43**, « chiffres à trouver » : voir ci-dessus), la familiarité, les
  maladies, le comportement (troupeau, peur), l'âne, le dindon, le ver à soie.
- **Atelier** : abreuvoir en pierre 200 L (**420 kg**) ou en bois (**30 kg**) ; mangeoire 1,5 m (**18 kg**) ;
  râtelier à foin (**12 kg**) ; pierre à sel 10 kg ; licol en cuir (**0,5 kg**) ; joug de cou en frêne pour deux bœufs
  (**14 kg**) ; harnais de collier pour cheval (**12 kg**) ; cloche (**0,4 kg**).

<a id="g2"></a>

#### G2. Tuer, dépecer, tanner, tondre
- **Dans notre plan** : [RV35](../plan-realisme-astral/06-vivant.md), [RV46](../plan-realisme-astral/06-vivant.md).
- **Mods** : TFC, Butchercraft (+ Tannery), Butchery, Hunting Delight, Drop The Meat, Meadow (feutrage), TFC Textile.
- **Ce que font les mods** : TFC tanne en quatre bains de 6 h : eau de chaux, raclage, eau claire, tanin, et le tanin
  vient de l'écorce (`BarrelRecipes.java:65-81`) ; il en sort 1 à 3 cuirs selon la taille de la peau. Butchercraft pend
  la carcasse et la découpe morceau par morceau. Meadow feutre la laine à l'aiguille en 120 tics
  (`MeadowConfig:204`) et tond une « vache laineuse » pour 1 à 3 laines.
- **Réalité** : une carcasse de bovin rend **environ 56 % du poids vif** en carcasse et 65 à 70 % de la carcasse en
  viande vendable ; la peau pèse 6 à 8 % du poids vif. Le tannage végétal demande 20 à 60 jours en fosse de tanin
  (écorce de chêne à 10 à 12 % de tanin) ; le chaulage dure 1 à 2 semaines. Une brebis rend 2 à 5 kg de laine brute par
  an, dont 50 à 70 % de laine lavée.
- **Écart / verdict** : les durées de TFC (6 h) sont 100 fois trop courtes, mais **l'enchaînement est exact**.
  **Reprendre** l'enchaînement (chaux, raclage, rinçage, tanin) et la carcasse pendue de Butchercraft.
- **Chez nous** : en partie. `bete.rs::carcasse` donne déjà 0,56 pour la vache et 0,75 pour le cochon ; le **séchoir**
  de `shared/src/usa/machines.rs` transforme « cuir de bison → cuir en 10 jours » sans tannage : à refaire.
  Lots **RV35** (chasser et dépecer, partage de la carcasse « source à trouver » : voir ci-dessus) et **RV46**
  (fibres, étoffes, cuir : rouissage, filage, tannage).
- **Atelier** : crochet et palan de boucherie (**6 kg**) ; table de découpe en hêtre 1,5 × 0,8 m (**55 kg**) ; scie à
  os (**0,9 kg**) ; couteau à dépouiller (**0,15 kg**) ; chevalet à écharner (**9 kg**) ; fosse à tanin 2 × 1 × 1 m ;
  forces (ciseaux de tonte) en acier (**0,4 kg**) ; cardes (**0,6 kg**) ; rouet (**9 kg**).

### H. La pêche

<a id="h1"></a>

#### H1. Pêcher selon l'eau, l'heure et l'appât
- **Dans notre plan** : [RV44](../plan-realisme-astral/06-vivant.md).
- **Mods** : Tide, Aquaculture, Fishing Real, Fishermen's Trap, Go Fish, Fishing Made Better, River Fishing, Live Fishing.
- **Ce que font les mods** : Aquaculture range les poissons par **biome** et les fait apparaître jusqu'à 13 blocs sous le
  niveau de la mer (`aquaculture/.../AquacultureConfig`, `fishSpawnLevelModifier` 13) ; le **poids** du poisson existe
  mais est désactivé par défaut (`randomWeight` false) ; la table de butin pèse 85 pour les poissons, 10 pour les
  déchets, 1 pour les objets rares. Tide ajoute un **mini-jeu de ferrage** réglable
  (`tide-2/.../TideServerConfig.java:199-202`), un poids et une qualité par poisson (`:107-110`), des casiers
  (`crateWeight` 4,0), et choisit l'espèce selon le lieu, l'heure et l'appât par fichiers de données.
  Fishing Real ajoute la **tension de la ligne** et la fatigue du poisson. Fishermen's Trap pose des nasses passives.
- **Réalité** : une espèce se prend selon la température de l'eau, la saison de frai, l'heure (aube et crépuscule), la
  profondeur et l'appât. La truite vit entre 4 et 19 °C, la carpe entre 18 et 28 °C ; un filet maillant prend une
  gamme de tailles donnée par la maille (règle pratique : longueur du poisson ≈ 5 × la maille). **Ces chiffres sont de
  culture générale : je n'ai pas pu les sourcer par un lien pendant cette étude (partie 5).**
- **Écart / verdict** : le mini-jeu est une adresse de joueur, pas une loi : **écarter** le mini-jeu en tant que note,
  **reprendre** la tension de la ligne (c'est de la mécanique : force, élasticité, rupture), le poids réel du poisson,
  les nasses et les filets, le choix de l'espèce par le lieu.
- **Chez nous** : en partie. `server/src/peche.rs` (`attente:38`, `rod_use:45`, `reel:61`, `tick_hooks:114`) et
  `farm.rs::fishing_loot:19` tirent un butin ; `science/src/vivant/peuple.rs` sait déjà faire Schaefer et
  Rosenzweig-MacArthur (donc la pression de pêche sur un stock). Lot **RV44** (pêche selon l'eau : espèces du lieu,
  saison, heure, appât, filet, nasse — « effets à trouver »).
- **Atelier** : canne en bambou 3 m (**0,4 kg**) ; ligne en crin ou en lin (**0,05 kg**) ; hameçons en fil d'acier
  (**0,002 kg** pièce) ; flotteur en liège ; nasse en osier Ø 400 × 800 mm (**2,5 kg**) ; filet maillant 10 × 1,5 m en
  lin (**3 kg**) ; épuisette (**0,8 kg**) ; barque (lot transports).

### I. Les abeilles

<a id="i1"></a>

#### I1. Ruche, miel, hivernage, maladies
- **Dans notre plan** : [MO79](09-cuisine-et-vivant.md#mo79).
- **Mods** : Firmalife, Productive Bees, Forestry, Resourceful Bees, Realistic Bees, Buzzier Bees, Complicated Bees.
- **Ce que font les mods** : **Firmalife est le plus réaliste** : il faut **au moins 10 fleurs** autour, la ruche avance
  d'un cran par jour, tient 4 cadres, **essaime** quand elle est pleine, et la colonie perd 1/8 de sa population par jour
  si elle n'a pas de miel par temps froid (`firmalife/.../FLBeehiveBlockEntity.java`) ; elle mange 1 miel par 12 jours
  froids (`FLServerConfig.java:60`). Il simule même des **maladies** : couvain plâtré ou pétrifié si la pluie dépasse
  470 (1 chance sur 80 par jour), loque ou fausse teigne si la pluie est sous 50 ou la température sous −18 °C
  (1/400), petit coléoptère au-dessus de 27 °C (1/80), varroa si la ruche est obstruée (1/10).
  Productive Bees industrialise : centrifugeuse 300 tics (100 si motorisée, 10 FE/tic), couvoir 3 600 tics avec 20
  friandises, chambre d'élevage 6 000 tics (`productive-bees/.../ProductiveBeesConfig.java:99-148`).
  Forestry tient une vraie **génétique d'abeilles** (allèles : vitesse, durée de vie, fertilité, territoire, tolérance
  au froid, au soleil, à la pluie, effet) avec mutations par croisement.
- **Réalité** : une colonie compte 20 000 à 60 000 ouvrières en été, le couvain est tenu à **34 à 35 °C**, les abeilles
  ne volent guère sous 10 à 12 °C, butinent dans un rayon de 1 à 3 km, et il faut **6 à 9 kg de miel par mois d'hiver**
  (soit 15 à 25 kg de réserves pour passer l'hiver en climat tempéré). Le miel titre 17 à 18 % d'eau. Une ruche donne
  10 à 30 kg de miel par an. **Chiffres de culture générale, non sourcés par un lien ici (partie 5).**
- **Écart / verdict** : Productive Bees et Resourceful Bees inventent des abeilles de minerai et de diamant :
  **écarter**. **Reprendre** Firmalife presque tel quel (fleurs, cadres, essaimage, famine d'hiver, maladies liées au
  climat) et la génétique de Forestry (qui est du Mendel).
- **Chez nous** : très peu. `shared/src/temps.rs::RAYON_DE_MIEL` vaut 12 jours par cran et
  `server/src/terroir.rs::abeilles_autour:290` fait la pollinisation. Manque : la colonie (population, couvain, reine),
  les cadres, l'essaimage, l'hivernage, les maladies. Lots **RV41** et **RV42** (familles de maladies) s'y rattachent.
- **Atelier** : ruche à cadres en planches de pin 420 × 500 × 250 mm (**14 kg** vide) ; 10 cadres en bois + fil
  (**0,25 kg** pièce) ; ruche-panier en paille de seigle (**3 kg**) ; enfumoir en fer-blanc (**0,8 kg**) ; lève-cadre
  (**0,2 kg**) ; voile et gants ; extracteur à manivelle (fût en fer-blanc Ø 500 mm, **12 kg**) ; maturateur 50 L.

### J. Le corps

<a id="j1"></a>

#### J1. Chaud, froid, habits, vent
- **Dans notre plan** : [RV32](../plan-realisme-astral/06-vivant.md), [RV47](../plan-realisme-astral/06-vivant.md).
- **Mods** : Cold Sweat, Tough As Nails, Thermoo, Frostiful, Scorchful, Legendary Survival Overhaul, EnviroMine, Pyrofrost.
- **Ce que font les mods** : Cold Sweat tient **deux températures** : celle du lieu et celle du corps, avec une plage
  habitable de **10 à 37,8 °C** (50 à 100 °F, `MainSettingsConfig.java:52-57`), des dégâts de 2 toutes les 40 tics
  (`:66-70`), une **acclimatation** de 0,0077 par tic dans une fourchette de ±0,46 (`:119-127`), une **isolation cousue**
  dans les habits (chaque pièce a des alvéoles, 4 à 6 selon la pièce, `ItemSettingsConfig.java:271`) où l'isolation
  divise l'écart : `changeBy / (1 + insulation/2)` (`AbstractTempCap.java:276`), et un **âtre** qui chauffe une zone.
  Tough As Nails règle la température par retards (`TemperatureConfig.java`) et note le **mouillé**, la neige, le feu,
  la nuit. TFC fait monter la soif de 0 à +40 % entre 22 et 34 °C.
- **Réalité** : le bilan thermique du corps est M − W = C + R + E + S (ASHRAE/ISO 7730) ; l'isolation des habits se
  mesure en **clo** (1 clo = 0,155 m²·K/W, le confort assis à 21 °C) : pantalon + chemise à manches longues = **0,61 clo**,
  avec une veste = **0,96 clo** (tables ASHRAE 55 ; les valeurs d'ensembles viennent d'une copie secondaire, voir 5).
  Le vent et l'eau réduisent fortement l'isolation (un habit mouillé en perd l'essentiel).
- **Écart / verdict** : Cold Sweat est le plus proche du vrai (deux températures, isolation, acclimatation) mais reste
  en unités arbitraires. **Reprendre** l'isolation par pièce d'habit et l'acclimatation ; **refaire selon la loi** en clo
  et en watts, ce que notre noyau fait déjà.
- **Chez nous** : **déjà fait et meilleur**. `science/src/vivant/corps.rs` applique Gagge à deux nœuds avec
  `Autour{t, humide, vent, habits(clo), soleil, eau, effort}` et tue au-delà de 42,5 °C ou en dessous de 28 °C à cœur ;
  `server/src/organisme.rs::autour_du_corps:181` fournit le milieu. Lots **RV32** (mouillé, abrité, premiers habits —
  « perte d'isolation d'un habit trempé à trouver ») et **RV47** (vêtements portés, clo).

<a id="j2"></a>

#### J2. Fatigue, sommeil, blessures, soins, maladies
- **Dans notre plan** : [RV33](../plan-realisme-astral/06-vivant.md), [RV34](../plan-realisme-astral/06-vivant.md),
  [RV36](../plan-realisme-astral/06-vivant.md).
- **Mods** : First Aid, Legendary Survival Overhaul, Homeostatic, Body Health System, DiseaseCraft, Comforts,
  Sleep Tight, Steve's Realistic Sleep, Medical Remedies, Rough Tweaks.
- **Ce que font les mods** : **First Aid** découpe le corps en **8 parties** avec leur propre vie : tête 4, corps 6,
  bras 4, jambes 4, pieds 4 (`firstaid/.../FirstAidConfig.java:68-75`) ; la tête ou le corps à 0 tue (`:77-83`) ;
  la régénération naturelle est **coupée** par défaut (`:117-120`) et le sommeil ne rend que **7 % de la vie**
  (`:128-130`) ; un bandage rend 4 points à raison d'un toutes les 18 s et s'applique en 2,5 s, un plâtre 2 points
  toutes les 22 s en 3 s (`:111-112`) ; l'armure protège par partie touchée.
  DiseaseCraft donne de vraies maladies contagieuses ; Homeostatic et LSO empilent soif, température et énergie.
- **Réalité** : un adulte a besoin d'**au moins 7 heures de sommeil** par nuit (AASM/CDC, cdc.gov/sleep/about) ;
  la dette de sommeil dégrade l'attention dès 16 à 18 h d'éveil. Une fracture simple consolide en **6 à 8 semaines**
  (12 semaines pour un fémur) ; une plaie superficielle ferme en 7 à 14 jours ; le volume sanguin est d'environ
  70 mL/kg, soit 5 L pour 70 kg, et la perte de plus de 30 % met la vie en danger. **Les chiffres de fracture, de plaie
  et de volume sanguin sont de culture générale : non sourcés par un lien ici (partie 5).**
- **Écart / verdict** : **reprendre** les parties du corps de First Aid (8 zones, mort par tête ou tronc, soins qui
  prennent du temps, régénération coupée) ; **écarter** les potions de soin ; **refaire selon la loi** les durées.
- **Chez nous** : **prévu et non branché**. `corps.rs::blesser(litres_par_heure, sale)` existe mais **le serveur ne
  l'appelle jamais** ; `veille` et `dormi` sont comptés mais inutilisés ; `docs/plan-realisme.md` fixe déjà la guérison à
  1 point par 4 h et l'apnée à 45 s. Lots **RV33** (fatigue et sommeil, décision 10 : fatigue après deux nuits),
  **RV34** (plaies par zone, saignement, attelle, panneau Santé), **RV36** (retour à la vie), **RV49** à **RV52**
  (maladies en 4 familles, soigner, se protéger, médecine moderne ; décision 8 : pas de contagion entre joueurs).
- **Atelier** : bandes de lin bouillies (**0,05 kg**) ; attelle en bois et cuir (**0,3 kg**) ; aiguille et fil ;
  civière en perches et toile (**4 kg**) ; pilon et mortier pour les remèdes (voir A8) ; alambic 20 L en cuivre pour les
  teintures (tôle 1,2 mm, **5,4 kg** + serpentin 2 kg).

<a id="k"></a>

### K. Les bêtes sauvages
- **Dans notre plan** : [RV35](../plan-realisme-astral/06-vivant.md), [RV42](../plan-realisme-astral/06-vivant.md).

- **Mods** : Naturalist, Alex's Mobs, Unnamed Animal Mod, Hybrid Aquatic, Fish of Thieves, Crop Critters, Zawa.
- **Ce qu'ils font** : Naturalist et Alex's Mobs ajoutent des centaines d'espèces, dont beaucoup de **vraies** (cerf,
  sanglier, ours, blaireau, renard, loutre, héron…) avec des comportements simples (troupeau, fuite, territoire) ;
  Crop Critters met des **ravageurs** qui mangent les champs et des prédateurs qui les mangent. Le code de Naturalist
  n'a pas de source publique trouvée (voir partie 5) ; Crop Critters a été pris mais pas lu en détail.
- **Réalité** : une population suit Rosenzweig-MacArthur (proies, prédateurs, capacité de charge) ; la densité d'un
  cerf est de l'ordre de 5 à 20 pour 100 ha en forêt tempérée.
- **Verdict** : **reprendre** les espèces réelles seulement (écarter tout animal inventé) et les ravageurs de cultures.
- **Chez nous** : `science/src/vivant/peuple.rs` fait déjà la dynamique des populations et `server/src/gibier.rs`
  (`gibier_tue:93`, `gibier_nait:110`) gère le gibier. Lots **RV35** (chasse), **RV42** (ravageurs), **RN42**.

<a id="l"></a>

### L. Les machines de cuisine de la suite Create
- **Dans notre plan** : [MO77](09-cuisine-et-vivant.md#mo77), [MO29](03-deplacer-trier-commander.md#mo29),
  [RN43](../plan-realisme-astral/04-machines.md).

- **Mods** : Slice & Dice, Create Central Kitchen, Create: Food, Factory, Ratatouille, Café, Garnished, Deepfried,
  Some Assembly Required, Integrated Farming, Egg Production, Biotech, Bitterballen, Gears & Tavern, Create Horse Power.
- **Ce qu'ils font** : ils **automatisent** les gestes des mods de cuisine. Slice & Dice fait tourner la planche à
  découper et la marmite de Farmer's Delight par un axe ; Central Kitchen relie four, fumoir et marmite aux rouages ;
  Ratatouille ajoute batteuse, tour à compost (qui rend du **biogaz** brûlable, 4 000 tics par seau), moules à gâteau et
  à chocolat, four à ventilateur, bassin de pressage ; Some Assembly Required monte un sandwich pièce par pièce et le
  **presse** ; Create: Food frit en bassin (125 mB d'huile) ; Egg Production fait un œuf avec **2 graines et 100 mB
  d'eau** (`EggCollectorBlockEntity.java:37-39`) et le fait éclore en **300 tics** (`IncubatorBlockEntity.java:45`) ;
  Integrated Farming pose des perchoirs de 9 cases (`CIFServerConfig.java:61`), une moissonneuse aspirante de 10 blocs
  (`:31`) et un filet de pêche automatique (`:42-51`) ; Biotech met des animaux en boîte pour en faire des machines.
- **Écart / verdict** : **écarter** tout ce qui fabrique de la matière sans matière (œuf à partir de graines, vache
  mécanique, animal en boîte) et les éclosions de 15 secondes. **Reprendre** le principe : une machine-outil fait en
  série le geste qu'on a d'abord fait à la main — c'est **exactement notre règle 2** (`docs/plan-fabrication.md`) — et
  les machines réelles : hachoir, batteuse, pressoir, four à ventilateur, moule.
- **Chez nous** : **déjà prévu**. `docs/plan-ateliers.md` a dix machines réelles et la règle « une machine-outil ne fait
  la série qu'après une première pièce faite à la main » ; `shared/src/usa/machines.rs::BRAS` (75 W) et `tour()` donnent
  déjà l'énergie par tour de manivelle. Manque : l'attelage d'une bête ou d'une roue à eau à une machine de cuisine
  (lots **RN40**, **RN43**, **RV45**).

### Récapitulatif : ce qu'il faut pouvoir construire à l'atelier

Masses calculées depuis les vraies densités (fonte 7 200, acier 7 850, cuivre 8 960, granite 2 650, chêne 700,
argile cuite 1 900 kg/m³). Le poste indique l'atelier capable de faire la pièce (plan-ateliers).

| pièce | matière et dimensions | masse | poste |
|---|---|---|---|
| couteau de cuisine | acier 200 × 40 × 2 mm + manche bois | 0,18 kg | forge |
| couperet | acier 180 × 90 × 4 mm | 0,60 kg | forge |
| planche à découper | hêtre 500 × 350 × 40 mm | 4,9 kg | établi |
| pierre à aiguiser | grès 200 × 50 × 25 mm | 0,6 kg | taille de pierre |
| marmite | fonte 4 mm, Ø 240 × 220 mm, 10 L | 7 kg | fonderie |
| chaudron | cuivre 1,5 mm martelé, Ø 400 mm, 30 L | 9 kg | forge |
| pot de terre | argile 8 mm, 3 L | 1,6 kg | four à poterie |
| écumoire, louche | tôle d'acier percée + manche | 0,25 / 0,3 kg | forge |
| trépied de foyer | 3 barres d'acier Ø 12 mm, h 300 mm | 1,8 kg | forge |
| poêle | fonte, Ø 300 mm, fond 5 mm | 3,5 kg | fonderie |
| wok | tôle d'acier 1,5 mm, Ø 360 mm | 2,0 kg | forge |
| spatule, burette à huile | bois 350 mm / terre 0,5 L | 0,12 / 0,7 kg | établi, poterie |
| cuve à friture + panier | acier 2 mm, 350 × 300 × 200 mm, 15 L | 9 + 0,9 kg | forge |
| panier vapeur (×3 + couvercle) | lattes de bambou, Ø 300 × 80 mm | 3,2 kg | établi |
| couscoussier | cuivre étamé, 2 étages Ø 280 mm | 4,5 kg | forge |
| gril | barres d'acier Ø 8 mm, 600 × 400 mm | 4,2 kg | forge |
| broche + manivelle | acier carré 12 mm, 1 m | 1,4 kg | forge |
| chenets, lèchefrite | fonte / tôle | 6 / 1,8 kg | fonderie, forge |
| four à pain | 250 briques réfractaires 220 × 110 × 65 mm + chape | 750 + 300 kg | maçonnerie |
| pétrin | chêne 900 × 500 × 350 mm | 35 kg | établi |
| pelle de boulanger | hêtre, plateau 400 × 350 mm, manche 1,5 m | 2,2 kg | établi |
| banneton, racloir | osier Ø 220 mm / acier 120 × 80 × 1 mm | 0,35 / 0,08 kg | vannerie, forge |
| meules à grain (paire) | granite Ø 600 × 120 mm | 180 kg | taille de pierre |
| bâti de moulin | chêne 1,2 × 1,2 m + arbre Ø 120 mm | 120 kg | charpente |
| tamis, blutoir | cadre 400 mm + toile de soie 0,2 mm | 0,9 kg | métier à tisser |
| mortier + pilon | pierre Ø 200 mm | 4 + 0,6 kg | taille de pierre |
| pressoir à vis | chêne 1,0 × 0,6 × 1,6 m, vis acier Ø 40 mm, plateau fonte | 95 + 5,9 + 12 kg | charpente, forge |
| bac à fouler | chêne 1,5 × 1,0 × 0,5 m | 110 kg | charpente |
| bassine d'évaporation | acier 2 mm, 1,2 × 0,6 × 0,25 m | 28 kg | forge |
| seau à sève, chalumeau | bois 10 L / cuivre Ø 12 mm | 2,2 / 0,05 kg | établi, forge |
| tambour de torréfaction | tôle d'acier 1,5 mm, Ø 250 × 400 mm | 6 kg | forge |
| conche (rouleaux) | cuve acier 20 L + granite Ø 150 × 200 mm | 25 kg | forge, pierre |
| moules à tablette | fer-blanc 200 × 100 × 10 mm | 0,3 kg | forge |
| théière, passoire | terre 1 L / laiton | 0,8 / 0,1 kg | poterie, forge |
| glacière de table | chêne 600 × 400 × 400 mm + liège 30 mm + zinc | 22 kg | établi |
| scie à glace, pic | acier 1,2 m | 2,5 / 0,4 kg | forge |
| assiette, bol, plat | terre Ø 240 mm / 400 mL / étain | 0,45 / 0,3 / 0,8 kg | poterie, fonderie |
| balance à fléau + poids | laiton Ø 150 mm, poids 1 g à 1 kg | 2,8 kg | tour d'horloger |
| poêle à sel | tôle d'acier 2 mm, 1 × 1 m | 16 kg | forge |
| jarre à saumure / salaison | grès 30 L / 50 L | 12 / 26 kg | poterie |
| seau de traite | bois cerclé 10 L | 2,4 kg | tonnellerie |
| écrémeuse à main | fer-blanc Ø 300 mm + disques + manivelle | 14 kg | centre d'usinage |
| baratte | chêne 20 L (bâton) / 30 L (manivelle) | 8 / 16 kg | tonnellerie |
| moule à beurre | hêtre, 250 g | 0,3 kg | établi |
| chaudron de fromagerie | cuivre 50 L | 14 kg | forge |
| lyre à caillé | cadre 400 × 300 mm + fils Ø 0,5 mm | 1,2 kg | forge |
| moule à fromage perforé | bois ou fer-blanc Ø 200 × 150 mm | 1,5 kg | établi, forge |
| presse à fromage à levier | chêne + levier 1,5 m + pierre 20 kg | 45 kg | charpente |
| claies d'affinage, brosse | épicéa / soie de porc | 3 / 0,2 kg | établi |
| cuve de trempage | chêne 100 L | 28 kg | tonnellerie |
| touraille | briques + tôle perforée 1 × 1 m | 120 kg | maçonnerie |
| chaudron de brassage | cuivre 80 L | 19 kg | forge |
| cuve de fermentation + barboteur | chêne 100 L, bonde, verre | 30 + 0,2 kg | tonnellerie, verrerie |
| barrique | chêne 225 L | 45 kg (vide) | tonnellerie |
| siphon de soutirage, bouteilles | cuivre / verre 0,75 L | 0,6 / 0,5 kg | forge, verrerie |
| jarre à choucroute + pierres | grès 20 L | 18 kg | poterie |
| vinaigrier | chêne 10 L, bonde haute | 4 kg | tonnellerie |
| claie de séchage | cadre pin 1 × 0,6 m + toile de lin | 2,0 kg | établi, tissage |
| fumoir + conduit enterré | planches 0,8 × 0,6 × 1,8 m, conduit 3 m | 95 kg | charpente |
| bocaux à joint | verre 1 L + caoutchouc | 0,6 kg | verrerie |
| autoclave | acier 4 mm, 25 L, soupape | 22 kg | centre d'usinage |
| gourde, cruche, seau | cuir 1 L / terre 2 L / bois 10 L | 0,3 / 1,1 / 2,4 kg | cuir, poterie, tonnellerie |
| filtre à sable et charbon | tonnelet 30 L garni | 12 kg | tonnellerie |
| greffoir | acier 90 × 20 × 2 mm | 0,07 kg | forge |
| treillis | perches de châtaignier 2 × 2 m | 9 kg | établi |
| châssis de serre | bois + verre 2 × 1 m | 35 kg | charpente, verrerie |
| abreuvoir | pierre 200 L / bois | 420 / 30 kg | taille de pierre |
| mangeoire, râtelier | bois 1,5 m | 18 / 12 kg | charpente |
| joug de cou (2 bœufs) | frêne | 14 kg | établi |
| harnais de collier | cuir et bois | 12 kg | cuir |
| palan et crochet de boucherie | acier | 6 kg | forge |
| table de découpe | hêtre 1,5 × 0,8 m | 55 kg | charpente |
| scie à os, couteau à dépouiller | acier | 0,9 / 0,15 kg | forge |
| chevalet à écharner | bois | 9 kg | établi |
| forces, cardes, rouet | acier / bois et fil | 0,4 / 0,6 / 9 kg | forge, établi |
| canne, ligne, hameçons | bambou 3 m / lin / acier | 0,4 / 0,05 / 0,002 kg | établi, forge |
| nasse, filet maillant | osier Ø 400 × 800 mm / lin 10 × 1,5 m | 2,5 / 3 kg | vannerie, tissage |
| ruche à cadres (10 cadres) | pin 420 × 500 × 250 mm | 14 + 2,5 kg | établi |
| ruche-panier | paille de seigle | 3 kg | vannerie |
| enfumoir, lève-cadre | fer-blanc / acier | 0,8 / 0,2 kg | forge |
| extracteur à miel | fer-blanc Ø 500 mm + manivelle | 12 kg | centre d'usinage |
| attelle, bandes, civière | bois et cuir / lin bouilli / perches et toile | 0,3 / 0,05 / 4 kg | établi, tissage |
| alambic | cuivre 1,2 mm, 20 L + serpentin | 5,4 + 2 kg | forge |

### Récapitulatif : les vrais gestes à ajouter

1. **Peser** avant tout (balance, grammes) : sans cela aucune recette libre ne tient.
2. **Découper** : nombre de coups, fil de la lame, épaisseur obtenue, tas de morceaux pesés.
3. **Chauffer** : allumer, entretenir, juger à la fumée et au bruit, et non à une barre.
4. **Remuer, écumer, retourner, arroser** : gestes répétés qui changent le résultat.
5. **Goûter et saler** en cours de cuisson.
6. **Attendre vraiment** : lever, cailler, fermenter, affiner, sécher, fumer, tanner — en jours, pas en secondes.
7. **Soigner les bêtes** : donner à manger **et à boire**, approcher, habituer, traire, tondre.
8. **Entretenir la terre** : labourer, semer, sarcler, arroser, amender, tourner les cultures.
9. **Ranger au bon endroit** : cave, garde-manger, glacière, jarre, bocal — et surveiller ce qui s'abîme.
10. **Se soigner** : laver, bander, attelle, repos, sommeil.

## 3. Mods écartés

| mod (ou groupe) | pourquoi |
|---|---|
| Ender's / Nether's / My Nether's Delight, Create Confectionery, Sweets & Treats | ingrédients inventés, rien de réel |
| Productive Bees, Resourceful Bees, Career Bees, Modular Bees | abeilles de minerai, de diamant, de lave : matière créée de rien |
| Create Mechanical Cow, Create Condensed Milk, Create Mechanical Chicken | lait et œufs sortis de rien, sans bête |
| Cooking for Blockheads (vache en bocal) | une vache enfermée qui donne du lait à chaque tic : matière de rien |
| Create Egg Production | un œuf pour 2 graines et 100 mB d'eau, éclosion en 15 s |
| Create Biotech | animaux mis en boîte et montés sur un axe comme des pièces |
| Kaleidoscope (sac-repas de transmutation), Create Flavored | transmutation d'aliments |
| Create Café (recettes Blood Magic / Botania), Growthcraft (abeilles Mystical Agriculture) | recettes magiques d'autres mods |
| Tide (mini-jeu), Stardew Fishing, Starcatcher | la prise dépend de l'adresse au clavier, pas de la pêche |
| Rough Tweaks, Medical Remedies (potions), Immersive Healing | soins par potion ou par objet magique |
| Vinery, Brewin' and Chewin' (effets de l'alcool) | l'âge du vin donne des niveaux d'effet de potion |
| Comforts, Sleep Tight (sacs de couchage) | dormir partout sans abri ni chaleur |
| Spice of Life (Apple Pie, Potato) | variantes de la même idée que Carrot, rien de neuf |
| AppleSkin, AppleCore | pure interface (à garder comme idée d'affichage, pas comme mécanisme) |
| Pizzacraft, Sushi Go Crafting, Indian Foods, Createdoener, Create Cola Factory | catalogues de plats, aucune loi |
| Chefs Delight, More Delight, Collector's Reap, Bountiful Fares, Veggies Delight | ajoutent des aliments, reprennent les machines des autres |
| Farmer's Respite, Create Delicious Teas | thé et café sans température d'infusion ; déjà couvert par HerbalBrews |
| Eating Animation, Order to Cook, Let Me Feed You | animation et confort d'interface |
| Better Than Wolves | très ancien (1.5), idées reprises depuis par TFC ; licence et code illisibles sans reconstruire |

## 4. Idées rares à ne pas perdre

- **Le vin garde son terroir** : date de fabrication, date d'ouverture, étiquette, climat de Köppen et sol dans
  l'objet lui-même — Firmalife (`wine/WineComponent.java`).
- **Maladies des abeilles liées au climat** : pluie, froid, chaleur, ruche obstruée, chacune avec sa probabilité
  quotidienne — Firmalife.
- **Le four doit être séché avant de servir**, et il faut une pelle sinon on brûle le pain — Firmalife.
- **Saumurer avant de fumer**, sinon pas de fumage — Firmalife.
- **Écumer la marmite** fait gagner du temps — Meadow.
- **Densité de la soupe** (ingrédients par part) qui décide si c'est un bouillon ou une purée — Caupona.
- **Le plomb de la vaisselle passe dans le vin** (noix plombée, épices qui réagissent au plomb) — Caupona.
- **Cheminée qui accumule la suie** et qu'il faut ramoner — Caupona.
- **Hypocauste** : un foyer qui chauffe un sol et des bains à 4 blocs — Caupona.
- **Huit formes de découpe** comptées en deux sens, chacune avec son absorption de chaleur — Cuisine (Snownee).
- **Le joueur nomme son plat** et le nom reste — Cuisine, Culinary Construct.
- **Fenêtre de cuisson par ingrédient** (cru / bon / trop cuit / brûlé si on ne remue pas) — Cuisine Delight.
- **Meule liée à une bête attelée** — Kaleidoscope Cookery.
- **Paniers vapeur empilés**, chacun avec son avancement, couvercle obligatoire — Kaleidoscope Cookery.
- **Foulage aux pieds** : 12 sauts pour un bac plein — Vinery.
- **Cave : vieillissement 1,5 fois plus rapide sans lumière du ciel** — Vinery.
- **Cuve à étapes avec ou sans couvercle** (donc avec ou sans air) — Extra Delight.
- **Ferments très longs** : œuf de cent ans à 216 000 tics — Vintage Delight.
- **Bocal à culture** pour faire pousser son levain ou sa levure, puis le repiquer — Growthcraft.
- **Torréfaction du grain par niveaux** (pâle, ambré, ambré foncé) — Growthcraft.
- **Présure tirée d'un champignon ou d'un estomac** — Growthcraft.
- **Traits de conservation multiplicatifs** (salé, fumé, séché, en cave, en bocal) — TFC, Firmalife.
- **Les rats attaquent les vivres mal rangés** — TFC.
- **Boire la pluie** goutte à goutte — TFC.
- **Une bête jamais approchée ne mange pas et ne se reproduit pas** — Animania.
- **La mère perd son petit si elle a faim et soif** — Animania.
- **Pierre à sel** qui retient les bêtes autour et s'use — Animania, Hearth & Harvest.
- **Bouses au sol où l'on marche**, qui disparaissent avec le temps — Hearth & Harvest.
- **Les corbeaux mangent les champs** et l'épouvantail les chasse — Hearth & Harvest.
- **Le maïs mûr bloque le passage** (on ne traverse pas un champ de maïs) — Hearth & Harvest.
- **Entaille d'arbre** pour la sève, une chance par deux secondes — Hearth & Harvest.
- **Mauvaises herbes qui tuent la culture si on ne sarcle pas** — AgriCraft.
- **Génome de graine à 6 caractères, croisement par voisinage, analyseur de semences** — AgriCraft.
- **Vie par partie du corps**, régénération naturelle coupée, sommeil qui ne rend que 7 % — First Aid.
- **Isolation cousue dans les habits**, par alvéoles et par pièce — Cold Sweat.
- **Acclimatation** lente au chaud et au froid — Cold Sweat.
- **Boire dans ses mains** — Tough As Nails, Slurp.
- **Couper la partie pourrie d'un aliment** — Decay (CurseForge).
- **Tension de la ligne et fatigue du poisson** — Fishing Real.
- **Nasses et casiers passifs** — Fishermen's Trap, Tide.
- **Conduire un troupeau à cheval par la pression** — RanchCraft (CurseForge).
- **Allures, élan et endurance du cheval** — Horsing Around (CurseForge).
- **Durée du jour qui change avec la sous-saison** — Serene Seasons Extended (CurseForge).
- **Champignons réels avec leurs vrais poisons** — Shroomtopia (CurseForge).
- **Comptoir romain à jarres** (dolium) d'où l'on sert les parts — Caupona, Thermopolium.

## 5. Ce que je n'ai pas pu lire ou vérifier

**Code non public ou introuvable** : Pam's HarvestCraft 2 (Crops et Trees ; seul *Food Core* est sur GitHub),
Genetic Animals, Naturalist, Butchery, Butcher's Delight, Cultural Delights (renvoie vers un site privé),
Create Confectionery, Create Winery, Create Cheese, Farmer's Respite, Survive, RealPain, Meds and Herbs,
Animal Husbandry, Actual Fishing, Cattlestrophic, Tom's Livestock Overhaul, Calories, Pantry, Realistic Farmland,
Health and Disease Mod. CurseForge refuse la lecture automatique : je n'ai lu ces mods **ni en code ni autrement**, je
ne dis donc rien de leur contenu au-delà du titre et de la description de la liste.

**Pris mais pas lu faute de temps** (le code est dans `sources/`) : Croptopia, Simple Farming,
Pam's Food Core, Pam's BrewCraft, Hatchery, Unnamed Animal Mod, horse-colors, DiseaseCraft Remastered, EnviroMine,
Pyrotech, WaterSource, FoodFunk, SpoiledZ, Homeostatic, Legendary Survival Overhaul, Metabolism, NutritionZ,
Dynamic Nutrition, Nutrition, Spice of Life (Carrot et Onion), Artisanal, TFC-Ambiental, TFC Textile, Brewery (Patbox),
Vintner, Dynamic Trees, Productive Trees, Resourceful Bees, Complicated Bees, Go Fish, Fishing Made Better,
River Fishing, Live Fishing, Overhauled Livestock, Crop Critters, Grounded, Manure, Kaleidoscope Grilling,
Miner's Delight, Corn Delight, Fruits Delight, Butchercraft et son Tannery, Culinary Construct, Quality Food, Salt,
AppleSkin, Delightful, Create Garnished, Create Deepfried, Create Bitterballen, Gears & Tavern, Create Horse Power.
Pour Forestry et AgriCraft je n'ai lu que la structure de la génétique, pas les valeurs ; pour Aquaculture, Tide et
Fishing Real, seulement la configuration.

**Valeurs réelles que je n'ai pas pu sourcer par un lien** (elles sont signalées comme telles dans le texte ; elles
viennent de ma culture générale et doivent être vérifiées avant d'entrer dans le plan) : durées et températures du
maltage (trempage, germination, touraillage) ; plages de température des poissons d'eau douce et règle de la maille ;
population et réserves d'hiver d'une colonie d'abeilles, température du couvain ; délai de consolidation d'une
fracture, durée de fermeture d'une plaie, volume sanguin ; température et durée du yaourt ; rendement en litres de lait
par kilo de fromage (la FAO ne donne que 10 à 28 kg pour 100 kg de lait) ; diffusivité thermique de la viande
(les valeurs publiées sont très dispersées) ; pertes de masse à la friture et absorption d'huile ; rendement du
pressoir par fruit ; oxygène traversant un fût ; tanin de l'écorce de chêne et durée du tannage en fosse ;
rendement en laine par brebis ; densité de gibier.

**Tables que je n'ai pas pu ouvrir** : *USDA Table of Nutrient Retention Factors, release 6* (pertes de vitamines par
mode de cuisson) et *USDA Table of Cooking Yields for Meat and Poultry, release 2* (rendements et pertes d'eau à la
cuisson) : les pages d'index existent, les fichiers CSV et PDF n'ont pas pu être lus pendant l'étude. La table Ciqual
n'a pas été consultée : les apports de référence cités viennent de l'énoncé général des recommandations, pas de la table.

**Recherche refusée** : une recherche sur les valeurs D et z des spores (barème de stérilisation) a été **refusée par le
filtre de sécurité de l'outil de recherche**. Je me suis rabattu sur les barèmes publiés du NCHFP (116 à 121 °C,
20 à 100 min, limite pH 4,6). Le lot **RV48** demande ces valeurs : il faudra les prendre dans un manuel papier.

**À signaler** : les dépôts `terrafirmacraft` et `firmalife` contiennent un fichier `AGENTS.md` qui s'adresse à un
agent automatique. Je ne l'ai pas lu et je ne l'ai pas suivi, comme le demandent les consignes.

**Sur les chiffres de téléchargement** : ceux du tableau 1 viennent de l'API Modrinth. CurseForge en donne de bien plus
gros pour les mêmes mods (AppleSkin : 106 M sur Modrinth, 537 M sur CurseForge) ; les deux ne s'additionnent pas.

## Sources des valeurs réelles

- FAO-56, coefficients culturaux : <https://www.fao.org/4/x0490e/x0490e0b.htm>
- FAO, traction animale (10 à 12 % et 12 à 14 % du poids vif) : <https://www.fao.org/4/W0613T/w0613T0g.htm>
- FAO, petite laiterie (présure, beurre, fromage) : <https://www.fao.org/4/t0045e/t0045e04.htm>,
  <https://www.fao.org/4/t0251e/T0251E13.htm>, <https://www.fao.org/4/t1265e/t1265e14.htm>
- NCHFP, conserves (pH 4,6 ; 116 à 121 °C ; 20 à 100 min) :
  <https://nchfp.uga.edu/how/can/general-information/ensuring-safe-canned-foods/>
- CDC, rendre l'eau sûre (1 min, 3 min au-dessus de 2 000 m) : <https://www.cdc.gov/healthywater/emergency/>
- FSIS / foodsafety.gov, températures à cœur (63 / 71 / 74 °C) : <https://www.foodsafety.gov/print/pdf/node/10>
- AHDB RB209 section 2, fumiers : <https://ahdb.org.uk/rb209-section2> ; blé sur blé : <https://ahdb.org.uk/take-all>
- PDA, exportations du blé (6,5 kg P2O5 et 5,5 kg K2O par tonne) : <https://www.pda.org.uk/>
- Cornell, compostage (C/N 25 à 30, 50 à 60 % d'eau, 55 à 71 °C) : <https://compost.css.cornell.edu/Factsheets/FS1.html>
- Cendre de bois : <https://extension.umaine.edu/publications/2279e> et le guide de l'UNH (« using wood ash »)
- Lacto-fermentation (2,25 à 2,5 % de sel, 3 à 4 semaines) : <https://extension.psu.edu/lets-preserve-sauerkraut>
- Sirop d'érable, règle de 86 : UNH Extension, « Maple Sugaring Tips for Beginners »
- Eau bue par les bêtes : <https://www.ontario.ca/page/water-requirements-livestock> et DAERA (« water advice livestock »)
- Sommeil (7 h au moins) : <https://www.cdc.gov/sleep/about/>
- Isolation des habits en clo (0,61 et 0,96) : table d'ensembles d'ASHRAE 55 (lue dans une copie secondaire)
- Points de fumée et température de friture (170 à 190 °C) : table « Smoke point » des huiles de cuisson
- Diffusivité thermique des aliments : <https://www.engineeringtoolbox.com/foodstuff-thermal-diffusivity-d_2176.html>
- Pain (mie à 96 à 98 °C, four 230 à 250 °C) : King Arthur Baking, « using a thermometer with yeast bread »

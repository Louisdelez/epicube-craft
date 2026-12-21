# 05. La surface vivante (lots V)

> La Terre nue de [la fiche 04](04-terre-nue.md) n'a que de la roche, de la terre, du sable et de l'eau. Ici, elle prend ses couleurs : forêts, prairies, déserts, toundra, marais, glaciers, lacs, rivières et plages, là où ils sont vraiment. Et rien de ce que l'homme a fait.
>
> Rien n'est programmé. Les textures suivent le style du jeu : pixel art net, façon Minecraft.

## 1. D'où vient chaque bloc de surface

Pour chaque colonne, le service Terre combine cinq choses :

1. la **classe de couverture** (WorldCover, à 10 m) ;
2. le **climat** (Köppen-Geiger, à 1 km) ;
3. l'**altitude** et la **latitude** (limite des arbres, limite des neiges) ;
4. la **pente**, calculée sur le relief (au-delà d'environ 45°, la roche affleure) ;
5. la **roche du sous-sol** (GLiM), pour la couleur des falaises et des déserts.

| Classe WorldCover | Dans le jeu |
|---|---|
| 10 Couvert d'arbres | sol forestier, arbres choisis selon le climat et l'altitude |
| 20 Arbustes | buissons, sol sec ou de garrigue selon le climat |
| 30 Prairie | herbe, fleurs selon le climat |
| 40 **Champs** | **remplacés** par la végétation naturelle du climat (forêt ou prairie) |
| 50 **Bâti** | **remplacé** par la nature des alentours |
| 60 Sol nu ou clairsemé | roche, gravier, sable ou dunes selon la pente, le climat et la roche |
| 70 Neige et glace | neige, puis glace (voir glaciers) |
| 80 Eau permanente | eau (lacs et rivières à leur niveau, voir plus bas) |
| 90 Zone humide herbacée | marais, tourbe |
| 95 Mangroves | mangrove sur vase, en eau salée |
| 100 Mousses et lichens | toundra |

**On réutilise d'abord les blocs existants.** Les trois pays en ont déjà beaucoup : herbes, terres, sables, roches comme le granite gris, arbres. On ne dessine que ce qui manque, et la liste sort du lot V1.

## 2. Effacer l'homme

- **Les champs et les villes** redeviennent ce que le climat y ferait pousser (décision 10).
- **Les lacs de barrage** : HydroLAKES dit lesquels sont des retenues. On garde l'eau comme un lac naturel, et le mur du barrage devient de la roche (décision 11). Le relief nu en garde parfois une trace : le lot V2 la cherche et l'arrondit.
- **Carrières, talus et grandes mines à ciel ouvert** : un relief à 30 m les montre à peine. Les plus grandes restent : on ne peut pas inventer le terrain d'avant.
- **Les côtes gagnées sur la mer** (polders, îles artificielles) restent comme le relief les donne. Les reconstruire demanderait des données d'avant leur création.

## 3. L'eau

- **La mer** remplit tout ce qui est sous `y = 0` et relié à l'océan. Elle est **immobile** tant qu'aucun joueur n'y touche : on ne simule pas un océan entier.
- **Les lacs** sont posés à leur vraie altitude de surface (HydroLAKES), même ceux qui sont plus hauts que la mer, comme le Léman à 372 m ou le Titicaca à 3 812 m.
- **Les rivières** sont creusées le long de leur tracé (HydroRIVERS) :
  - largeur et profondeur selon leur **débit** ;
  - un fond qui **descend toujours** de la source à l'embouchure ;
  - les très grands fleuves, comme l'Amazone ou le Saint-Laurent, sont déjà de l'eau dans WorldCover : on prend leur vraie largeur.
- **Plages et falaises** : sable là où la côte est basse et douce, roche là où elle est raide.

## 4. Les glaces

- **Calottes de l'Antarctique et du Groenland** : la vraie épaisseur de glace au-dessus de la vraie roche (BedMachine), jusqu'à plus de 4 km de glace. Les plates-formes de glace flottent sur la mer, avec l'eau dessous.
- **Glaciers de montagne** : WorldCover dit où ils sont, pas leur épaisseur. Une règle la déduit de la pente et de la taille du glacier : quelques dizaines de blocs, plus au centre qu'aux bords.
- **Banquise** : seulement la glace permanente (l'océan Arctique central). Pas de banquise qui fond et revient avec les saisons (décision 8).

## 5. Le sous-sol proche

- **Le sol** : quelques blocs de terre, plus épais en plaine et en climat humide, absent sur les pentes raides et en haute montagne.
- **La roche** : la classe GLiM du lieu donne la roche dominante, puis le jeu choisit ses blocs.

| Classe GLiM | Roche dans le jeu |
|---|---|
| sédiments meubles | gravier, sable, argile |
| grès et schistes sédimentaires | grès, ardoise |
| carbonates | calcaire |
| volcaniques basiques | basalte |
| volcaniques acides | rhyolite et tuf |
| plutoniques | granite, gabbro |
| métamorphiques | gneiss, schiste |
| évaporites | sel, gypse |

- **Minerais et grottes** : la petite seed les place, avec les générateurs existants, en tenant compte de la roche. Pas de charbon dans le granite, par exemple.

## 6. Arbres et plantes

- **D'abord les espèces des pays** : les arbres japonais au Japon, américains en Amérique du Nord, suisses dans les Alpes.
- **Ailleurs**, des espèces par grand climat : forêt tropicale humide, savane, forêt boréale, forêt méditerranéenne, désert. Chacune demande de nouveaux dessins, à faire une région à la fois.
- **La densité** vient de WorldCover. **La limite des arbres** dépend de la latitude et du climat : environ 2 000 m dans les Alpes, 4 000 m sous les tropiques, 0 m dans la toundra.

## 7. Les lots

| Lot | Ce qu'on fait | Dépend de | C'est fini quand |
|---|---|---|---|
| **V1** | La table : classe × climat × altitude × pente → blocs de surface et sous-couches ; liste des blocs qui manquent | S5, D9 | chaque combinaison donne un bloc ; la liste des blocs à dessiner est écrite ici |
| **V2** | Effacer l'homme : champs et villes redevenus nature, retenues en lacs, murs de barrage en roche | V1, D8 | aucune case « champ » ni « bâti » dans le jeu ; les vingt plus grands barrages vérifiés en photo |
| **V3** | Mers, côtes, plages, falaises, banquise permanente | S5 | photos : la côte bretonne, les fjords de Norvège, une plage des Caraïbes |
| **V4** | Lacs à leur niveau, rivières creusées selon leur débit et toujours en descente | D8, S5 | aucune rivière ne remonte ; le Léman, le Titicaca et la mer Caspienne sont à leur niveau |
| **V5** | Calottes, plates-formes de glace et glaciers de montagne | D6, S5 | la glace de l'Antarctique fait plus de 4 000 blocs au plus épais ; le glacier d'Aletsch se voit |
| **V6** | Arbres et plantes : espèces des pays d'abord, puis par grand climat | V1 | photos : forêt amazonienne, taïga, savane, Alpes ; aucune espèce hors de son climat |
| **V7** | Le sous-sol proche : sol, roches GLiM, minerais et grottes selon la roche | V1 | une coupe sous le Jura montre du calcaire, une coupe sous l'Islande du basalte |
| **V8** | Vingt lieux de contrôle photographiés, à juger : Sahara, Amazonie, Himalaya, Islande, Groenland, Sibérie, Grande Barrière, Cervin, Grand Canyon, Fuji… | V2 à V7 | les photos sont prêtes pour Louis |

**À la fin de V8, troisième moment pour juger en jeu** : la Terre a ses couleurs, et l'on reconnaît une région à son sol et à ses arbres.

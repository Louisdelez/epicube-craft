# Le réalisme : audit, fluides et ciel

Demande de Louis (01/01/2027) : « Fais un audit complet et repère tout ce qui n'est pas réaliste, qui ne respecte pas nos mécaniques… et améliore-les. Refais
également la lave et l'eau, la mécanique des fluides… Refais également le ciel, les nuages… »

« Nos mécaniques » : chaque chose a sa taille, son poids, son temps, sa chaleur ; rien ne naît de rien et rien ne disparaît.

## 1. Ce que l'audit a trouvé

| Ce qui n'était pas vrai | Ce qu'il en est maintenant |
|---|---|
| Une source d'eau ou de lave coule sans fin, sur sept blocs | chaque litre est compté ; ce qui coule ici manque là-bas |
| Un seau porte un mètre cube (une tonne) | dix litres : un centimètre d'eau sur un mètre carré |
| L'eau touche la lave : un bloc d'obsidienne ou de pierre, tout de suite | la lave fige par sa croûte, au temps du monde ; vite trempée et mince, elle fait du verre (obsidienne) |
| On tombe à 32 m/s², on saute d'un bloc sans élan | 9,81 m/s², vitesse limite de 54 m/s, un vrai saut (50 cm), on se hisse à la force des bras |
| Un coup de poing repousse une vache de trois mètres ; tout le monde bondit pareil | sur la Terre, les poids se partagent le coup : un ours renverse un homme, une belette non, un poing ne déplace pas une vache. Chaque bête a ses bonds : trente centimètres pour un lapin, un mètre pour un renard qui mulote, trois mètres hors de l'eau pour une baleine |
| On flotte ou on coule pareil, chargé ou non | la poussée d'Archimède, et le poids de ce que l'on porte |
| La pompe du village donne de l'eau sans puits | elle puise dans l'eau qui est là |
| Un objet par terre disparaît au bout de cinq minutes | sur la Terre, il reste, en tas |
| Des billes vertes d'expérience sortent des bêtes et des minerais | plus rien de tel sur la Terre ; l'expérience reste à l'Astral, et la mort n'y touche plus ici |
| Une blessure se referme en quelques secondes si l'on a mangé | un point de vie en quatre heures éveillé, deux fois plus vite en dormant ; rien si l'on a faim ou soif |
| On retient son souffle quinze secondes | quarante-cinq |
| On renaît en pleine forme | on se relève affaibli et l'on a faim |
| On abat un tronc à coups de poing, et la roche aussi | un tronc veut une hache, la roche une pioche assez dure ; les premières se font de branches et de silex ramassés à la main |
| On retire le bas d'un arbre, le reste flotte | l'arbre entier se couche, loin du bûcheron, chaque tronc là où il tombe ; son feuillage part avec lui, sauf celui qu'un voisin tient |
| Un foyer se pose allumé et brûle sans fin | il se pose vide, veut du bois puis une flamme, et s'éteint quand il a tout mangé (1,5 kg par heure) |
| Un feu est deux planches de flammes en croix ; quitté puis retrouvé, il reste figé pour toujours | des langues inégales, claires au cœur et pointues ; retrouvé, il reprend et finit de brûler |
| On démonte à la main une machine sous tension sans rien sentir | le courant traverse le corps selon sa tension et la peau, sèche ou mouillée (CEI 60479) ; douze volts ne se sentent pas, cent vingt tuent |
| La neige qui tombe fait une couche toujours pareille | elle s'épaissit tant qu'il neige, jusqu'à un mètre, et fond couche par couche |
| Le pétrole n'existe qu'en bidon, au pied d'un derrick | il sort de terre là où il en sort vraiment, coule, flotte sur l'eau et brûle (partie 2) |
| Le fond des lagons et les plages des îles chaudes sont de sable jaune | du sable de corail, blanc, là où les coraux vivent : c'est lui qui rend l'eau turquoise |
| Des nuages carrés, toujours à la même hauteur ; un soleil et une lune carrés, trop gros | partie 4 |

Trois règles de monde les éteignent une par une : `vrai_corps`, `vrai_sac`, `vrais_gestes`. Les fluides et la pesanteur, eux, sont les mêmes partout.

## 2. Les fluides

Un seul moteur, `science/src/nappe.rs`, résout les **équations de Saint-Venant** colonne par colonne : chaque colonne d'eau a sa hauteur au centimètre, et
entre deux colonnes passe un courant qui a sa vitesse, son élan et son frottement (Manning). Sous un plafond, l'eau monte en pression ; par un trou, elle
sort en jet ; au-dessus d'un vide, elle tombe à la pesanteur.

| Loi | Ce que donne le moteur | Ce que dit la loi |
|---|---|---|
| Chute libre de 1,5 m | à moins de 3 % | ½ g t² |
| Une cuve percée (Torricelli) | coefficient 0,82 | 0,6 à 0,98 selon le trou |
| Le bord d'un lac (déversoir) | 91 % | q = 0,385 √(2g) h^1,5 par mètre |
| Un barrage cède (Ritter) | hauteur au mur à 1 % | 4/9 de la hauteur |
| Un lac dévale une pente raide | une nappe lisse, à la vitesse critique, qui s'amincit au front | idem |
| Deux vases communicants | même niveau à 2 % | même niveau |
| Deux cents mètres cubes lâchés, écrits puis relus | 200,000 m³ | rien ne se perd |
| Dix mètres cubes de pétrole sur un lac (Fay) | un cinquième plus large que la loi | le rayon croît comme la racine du temps |

- **L'eau de la nature** (mer, lac, fleuve) reste à son niveau tant que rien ne la dérange ; ouvrir un lac le fait couler pour de bon. Une mare de moins de
  deux mille mètres cubes se vide ; un grand lac et la mer, non.
- **Le sol boit** : le sable et le gravier plus que la terre, la roche rien. Une flaque sèche ; la pluie la remplit.
- **Un courant pousse** ce qui y est, et emporte ce qui n'est pas attaché.
- **Un arbre ne retient pas l'eau** : elle traverse ses feuilles et s'égoutte en filets sous la couronne.
- **Un caisson sous la mer** se remplit par son trou et s'arrête au niveau de la mer, l'air chassé.
- **Dans les mondes brûlants**, l'eau versée s'en va en vapeur.

### Les eaux du terrain

Le terrain posait lui-même des murs d'eau : au bord d'un lac, l'eau que voit le satellite prenait le niveau d'un ruisseau voisin, parfois huit mètres plus haut
(Montreux, Genève, Zurich). Les règles 6 du terrain (`outils/planete-recette/src/terrain.rs`) y remettent de l'ordre, sur toute la Terre :

- **Une même eau a un seul niveau** : ce qui touche un lac ou la mer prend le sien ; ailleurs, le relief le dit.
- **Une rivière descend** par crans d'un mètre, et ne tombe que là où le relief tombe : plus de six mètres d'un point mesuré au suivant (30 m). Victoria, Iguazu et
  Niagara sont là ; la chute du Rhin, que le relief voit mal, n'a que quelques mètres.
- **Elle ne remonte jamais.** Le relief tremble de quelques mètres : suivi tel quel, l'eau de la Limmat sortait du lac de Zurich à 403 m pour monter à 406. Son niveau est
  maintenant mesuré tout le long d'elle, là où les satellites voient son eau, puis remis dans le bon sens : le plus proche des mesures qui descend toujours, et qui
  part du lac à son niveau. Sur 364 km de grandes rivières, dans vingt-quatre villes, l'eau remontait de 1 364 m en tout ; il en reste 103, aux confluents surtout.
- **Une chute a son rideau**, de la lèvre au bassin, avec ses embruns et son grondement. Un bloc posé dedans l'arrête ; ôté, elle reprend ; sa rivière bouchée, elle
  se tarit. À son pied, la roche est à pic : elle y a creusé son bassin, six mètres de fond sur une douzaine de large.
- **Entre deux eaux de hauteurs inégales, une digue** ; la face d'un barrage est sèche.
- Mesuré sur trente lieux connus : 4 120 mètres de murs d'eau avant, 341 après, tous à de vraies chutes ; sur cent vingt lieux au hasard, 3 235 avant, 6 après.
- **Les forêts d'algues** (laminaires) ne poussent plus que dans une eau qui reste sous 21,5 °C toute l'année : il n'y en a plus à Nice, à Athènes ni à Odessa ; il y en a à
  Brest, à Bergen, à Monterey et au Cap.
- Une partie d'avant garde son ancien terrain autour de ce qu'on y a changé, et passe au nouveau en soixante-quatre mètres, l'eau comprise.

### La lave

- Cent mille à un million de fois plus visqueuse que l'eau, avec un seuil : sous une certaine épaisseur, elle ne coule plus (fluide de Bingham).
- Elle **refroidit par sa croûte**, qui épaissit comme la racine du temps (13 cm la première heure, comme mesuré à Hawaï) ; un mètre de lave fige en deux jours du
  monde. L'accélérateur du temps vaut aussi pour elle.
- Figée, elle est **basalte**, à la hauteur qu'elle avait. Noyée quand elle est mince, **obsidienne**.
- **Deux fois et demie plus lourde que l'eau, elle passe dessous** et la pousse de côté. Là où elles se touchent, l'eau bout : il faut deux milliards et demi de
  joules pour changer un mètre cube d'eau en vapeur, et la lave les perd. Le front de la coulée fige le premier.

### Le pétrole

Un brut léger, tel qu'il sort de terre : 870 kg par mètre cube, cinquante fois plus épais que l'eau.

- **Il flotte.** La surface de l'eau est son sol, et l'eau porte presque tout son poids : seuls le poussent les 13 % qui lui manquent pour peser autant qu'elle. Un
  mètre cube fait un rond de dix mètres en dix secondes.
- **L'eau monte, il monte avec elle** ; elle fuit par une brèche, il la suit. Versée dans une flaque de pétrole, elle passe dessous et la soulève. La lave aussi, et
  elle l'allume.
- **Par terre**, il gagne les creux, et enduit les marches qu'il descend ; la terre et le sable le boivent cinquante fois moins vite que l'eau, et ses essences
  s'envolent.
- **Il brûle par sa surface**, de 3,3 mm par minute (mesures du NIST sur de grands bacs) : un centimètre dure trois minutes. Ses flammes ont deux mètres sur une flaque,
  cinq au milieu d'une grande, sous une épaisse fumée noire. Le feu court d'un bout à l'autre de la nappe ; de l'herbe qu'elle couvrait, il ne laisse que la terre.
- **L'eau ne l'éteint pas** : ni la pluie, ni un seau, qui coule dessous, bout, et fait tout sauter en flammes. Il faut l'étouffer, ou le laisser finir.
- **Un corps y coule** dès qu'il cesse de nager ; on n'y respire pas, on n'y voit rien. Une barque y flotte.
- **On le puise** au seau, dix litres par bidon, et on le reverse où l'on veut. Il s'allume au briquet, à une torche, à tout ce qui brûle à côté.

**D'où il sort.** Huit lieux connus : La Brea, McKittrick et Carpinteria en Californie, le Pitch Lake de la Trinité, le lac de Guanoco au Venezuela, Binagadi près de
Bakou, Oil Creek en Pennsylvanie (le premier puits y fut foré à côté d'un suintement), et la source de Korňa en Slovaquie. Ailleurs, un champ de pétrole sur trois
fuit par quelques bouches. Chaque bouche a sa croûte de bitume et rend deux litres par jour ; les deux lacs sont de bitume figé, sur lequel on marche. Rien ne sort sous une
maison, une rue ou une voie ferrée.

**Ce que l'on voit.** Un miroir noir : un quart de millimètre arrête toute la lumière. Il suit la houle de l'eau qui le porte, mais en éteint les rides (Cox et Munk ont
mesuré des pentes moitié moindres). Vers le bord il n'en reste que des microns : brun, puis irisé, puis gris, comme dans l'échelle de Bonn, qui sert à jauger les
marées noires vues d'avion.

### Ce qui n'est pas simulé

Le monde ne compte pas sous le centimètre : une vraie nappe continue de s'étendre des heures, jusqu'à n'avoir plus que quelques microns ; celle-ci s'arrête à un ou deux
centimètres, et ses bords irisés tiennent lieu du reste. Le courant d'une rivière ne l'emporte pas, et elle ne se voit pas de très loin. Aucune mesure sûre ne dit à quelle
vitesse le feu court sur un brut : les quarante centimètres par seconde sont choisis.

Les vagues de la mer restent un dessin, et elles ne poussent rien ; une nappe phréatique ne remonte pas ; au-delà de cinq mille colonnes en mouvement à la fois, l'eau va deux fois moins
vite plutôt que de ralentir le jeu.

## 3. Ce que l'on voit de l'eau et de la lave

La surface suit la hauteur de chaque colonne, en pente douce d'une colonne à l'autre, sans marche d'escalier : sur un terrain en terrasses, elle dévale d'un seul
tenant, et ne quitte le sol que pour tomber de plus d'un mètre. Un filet qui tombe est mince quand il passe peu d'eau. La couleur, elle, n'est plus peinte : elle se calcule (`eau_vue` et `lave_vue`, dans `client/src/shader.wgsl`).

### L'eau

| Ce que l'on voit | D'où cela vient |
|---|---|
| Transparente au bord, turquoise sur un fond de sable, bleu profond au large | chaque mètre d'eau boit un tiers du rouge, et bien moins de vert et de bleu, à l'aller comme au retour : loi de Beer-Lambert |
| Une mer chaude bleu outremer, une mer froide plus verte, un lac plus laiteux | ce que chaque eau porte : les types d'eau de Jerlov |
| Un miroir au loin, une vitre à ses pieds | les lois de Fresnel : 2 % de reflet à la verticale, tout en rasant |
| La rive, les arbres, les nuages et la lune dans le lac | le rayon réfléchi est suivi dans l'image, puis dans le ciel entier, même celui que l'on a au-dessus de la tête |
| La mer plus sombre que le ciel, d'un trait net à l'horizon | au loin, un pixel porte mille petites pentes : celles qui font face renvoient un ciel plus haut |
| Le fond qui semble plus proche et qui tremble | la réfraction (indice 1,33) |
| Le chemin d'étincelles sous le soleil | les pentes des rides selon le vent, mesurées par Cox et Munk |
| Des vagues plus longues quand le vent forcit, qui vont par groupes, et des risées qui courent dessus | le spectre du vent (Pierson et Moskowitz), seize longueurs d'onde de treize centimètres à cinquante-sept mètres ; une crête ne s'étend que sur trois ou quatre ondes |
| Les moutons : aucun sous cinq mètres par seconde, un centième de la mer à dix, un dixième à vingt, la mer blanche dans un cyclone | Monahan et O'Muircheartaigh |
| Les filets de lumière au fond | les caustiques : chaque ride est une lentille |
| Un fleuve brun, un marais vert | ce que l'eau porte : la couleur du biome dit sa charge |
| L'écume, en traînées blanches le long du courant | là où l'eau va vite et n'a plus d'épaisseur |
| D'en dessous, un disque clair au-dessus de soi et un miroir autour | la fenêtre de Snell : 48,6 degrés |
| Plus sombre et plus bleu en descendant | la même absorption, sur la hauteur d'eau au-dessus de l'œil |

La mer de l'horizon a la même optique que l'eau d'à côté, et ses hauts-fonds aussi : rien ne change de l'une à l'autre. Au loin comme de près, le fond est à sa
vraie profondeur et l'eau est un plan posé dessus : la rive est là où les deux se croisent. Le voile bleu de Minecraft sous l'eau n'existe
plus, et l'eau n'arrête plus le jour bloc par bloc : un fond de trente mètres se voit encore, en bleu.

**Une chute d'eau** quitte le bord en arc, claire comme du verre ; l'air qu'elle entraîne la blanchit, ses brins s'étirent à mesure qu'elle accélère, ses bords
s'effilochent, et son pied écume et lève des embruns, d'autant plus qu'elle tombe de haut. À l'horizon, les grandes chutes sont blanches aussi, entre des parois de roche
nue.

### La lave

- Sa couleur est celle d'un **corps noir** (loi de Planck) à la température de sa peau : 1 150 °C dans les joints qui s'ouvrent, orange ; 700 °C, rouge sombre ;
  plus rien sous 500.
- **La croûte** se fait en plaques, séparées de joints vifs, qui dérivent avec la coulée ; elles s'épaississent et s'éteignent à mesure qu'elle fige.
- **L'œil s'y habitue** : la même lave, terne au soleil de midi, éclaire la nuit.

### La fumée et la vapeur

Ce ne sont plus de petits carrés : des bouffées rondes, qui montent avec l'air chaud, suivent le vent dehors, s'étalent sous un plafond, gonflent et se diluent.

### Ce qui reste un dessin

Les vagues ont la bonne vitesse et la bonne pente pour leur longueur et pour le vent, mais la surface, elle, reste presque plate : une grosse mer ne soulève pas un
bateau. L'eau trouble l'est partout pareil dans un biome.

### La lumière au pied des murs

Un coin ne cache que du ciel : en plein soleil, il n'est presque pas plus sombre. Et les blocs clairs se renvoient la lumière : dans la neige, le sel ou le sable,
une ombre reste claire.

## 4. Le ciel de la Terre

Tout part de la lumière du soleil hors de l'air, qui vaut 1. Le reste en découle (`shared/src/planete/atmosphere.rs`, et le même calcul pour chaque pixel
dans `client/src/ciel.wgsl`).

| Ce que l'on voit | D'où cela vient |
|---|---|
| Le bleu, plus sombre en haut, pâle à l'horizon | la diffusion de Rayleigh par les molécules de l'air |
| Le halo blanc autour du soleil, la brume | la diffusion de Mie par les poussières et les gouttes |
| Le bleu du crépuscule | l'ozone, autour de vingt-cinq kilomètres : il mange le rouge et le vert |
| La bande rose au-dessus d'une bande bleu sombre, à l'opposé du soleil couchant | l'ombre de la Terre sur l'air |
| L'arc-en-ciel | une averse en face du soleil : 42° pour le rouge, 40° pour le violet, un second arc renversé à 51°, le ciel plus sombre entre les deux |
| L'anneau autour du soleil ou de la lune | les cristaux à six pans des voiles de glace : 22° |
| Le soleil rouge à l'horizon | la lumière y traverse trente-cinq fois plus d'air qu'à midi |
| Le ciel qui noircit quand on monte, le liseré bleu vu de l'espace | l'air s'amincit d'un facteur e tous les huit kilomètres |
| La mer bleue et les terres voilées, vues de l'espace | tout l'air est entre elles et l'œil : il y ajoute sa propre lumière |
| Les ombres et la couleur de la lumière au sol | ce qui reste de la lumière après l'air et les nuages |
| La pluie en filets fins, couchés par le vent ; un petit éclat au sol, un rond sur l'eau | beaucoup de petites gouttes et peu de grosses (Marshall et Palmer) ; un millimètre tombe à 4 m/s, quatre millimètres à 9 (Atlas) ; l'œil en garde la trace |
| La neige en flocons mous de quatre à treize millimètres, qui dérivent | un flocon tombe à un mètre par seconde : le vent l'emporte plus qu'il ne tombe |

**La mesure.** Les trois couleurs de l'écran ne sont pas trois raies : leurs coefficients sont ceux qui rendent, à moins d'un centième près, le même calcul fait
sur trente-deux longueurs d'onde. La lumière du ciel au sol, comparée à celle que l'on mesure :

| Hauteur du soleil | Le jeu | Mesuré |
|---|---|---|
| 60° | 8 800 lux | environ 10 000 |
| -0,8° (il se couche) | 640 | 450 |
| -6° (fin du crépuscule civil) | 6 | 3,4 |
| -12° (fin du crépuscule nautique) | 0,011 | 0,008 |

- **Le soleil et la lune** ont leur vraie taille : trente-deux minutes d'arc, l'ongle du petit doigt à bout de bras. Le soleil est plus sombre au bord. La lune a
  ses mers et ses cratères à leur place, sa vraie phase, son orientation, et la lumière cendrée. La pleine lune éclaire quatre cent mille fois moins que le soleil, un
  quartier dix fois moins qu'elle.
- **Les éclipses** de soleil montrent la couronne ; celles de lune la rougissent.
- **Les cinq planètes visibles à l'œil nu** sont là où elles sont vraiment (éléments orbitaux du JPL), avec leur éclat et leur couleur ; elles ne scintillent pas.
- **Les étoiles** scintillent d'autant plus qu'elles sont basses, pâlissent près de l'horizon et passent derrière la lune. **La Voie lactée** traverse la nuit, à sa place.
- **L'œil s'ouvre la nuit** et se ferme le jour, comme un vrai.

### Les nuages

- **Leur base** est là où l'air qui monte devient saturé : 125 mètres par degré d'écart entre la température et le point de rosée. Par temps sec, ils sont hauts ;
  par temps humide, bas.
- **Leur forme suit le temps** : petits tas de beau temps, grands tas l'après-midi quand le soleil chauffe le sol, nappe basse et grise sous la pluie, tour de dix
  kilomètres sous l'orage.
- **Ils ont un volume** : on entre dedans, on passe au-dessus. Le soleil les traverse, les borde de blanc, les rougit le soir ; leur ombre court sur la terre.
- **Le vent les pousse**, celui de leur altitude. Plus haut, entre huit et dix kilomètres, des voiles de glace peignés par le courant-jet.
- **De loin et de l'espace**, la même couverture, dessinée par les données ERA5 (moyennes de 1990 à 2019), et les vrais cyclones du jour (IBTrACS) avec leur œil et
  leurs deux bras en spirale.

### Ce qui n'est pas simulé

Les aurores, les trombes et les orages géants gardent le dessin qu'ils avaient. Pas de mirage, pas de rayon vert, pas d'étoile filante.

## 5. Les saisons

Sur la Terre, l'année se voit : la neige de la saison est déjà là quand on arrive, et les arbres changent. Rien ne s'en écrit sur le disque : la date, le lieu et l'altitude
le disent, donc tout le monde voit la même chose. L'année avance par pas de cinq jours, au temps du monde. L'Astral n'a pas de saisons.

### La neige au sol (`shared/src/planete/neige.rs`, `server/src/hiver.rs`)

- **Son épaisseur** : ce qui tombe s'ajoute, chaque degré au-dessus de zéro en fond une part (le modèle des degrés-jours, celui des hydrologues), sur les
  températures et les pluies mesurées. Comparée à seize stations, du Caire au Weissfluhjoch : dans la fourchette de ce qu'elles mesurent au premier janvier, au premier
  avril et au premier août.
- **Elle s'accroche ou non** : une pente raide la laisse glisser ; un toit la porte et abrite ce qu'il couvre ; un sapin en garde la moitié sur ses branches ; un hêtre nu la laisse
  passer. La mer, les lacs et la glace n'en gardent pas.
- **Elle couche les herbes, les fleurs et les buissons**, même hauts, qui reparaissent quand elle fond. Un jardin et un champ semé passent l'hiver dessous, comme ils étaient ;
  on dégage la neige à la main, la plante est là.
- Ce qu'on en dégage reste dégagé tant qu'on est là. Ce qui tombe sous les yeux du joueur s'y ajoute, et se sauve, lui.
- **C'est une nappe souple** : arrondie là où elle finit, tassée contre ce qui la dépasse ; épaisse, elle comble les marches du terrain.
- **Au loin aussi**, jusqu'à l'espace : la limite des neiges monte et descend avec l'année.

### Les feuilles (`shared/src/planete/feuillage.rs`)

- Trente-deux essences perdent leurs feuilles : le froid les fait tomber, ou la soif (baobab, teck, acacia…). Les autres restent vertes ; sous l'équateur, rien ne tombe.
- **Les dates** sont celles que l'on note sur place, à trois semaines près, en quatorze lieux : à Zurich, le hêtre sort ses feuilles fin avril et il est nu début novembre ; à
  Davos, le mélèze attend la mi-mai ; à Kyoto, l'érable rougit fin novembre.
- **Un arbre ne change pas d'un coup** : une touffe jaunit avant l'autre, chacune de la couleur de son essence, puis elles tombent une à une. Restent ses branches nues, de la
  couleur de son écorce.
- **Les cerisiers** fleurissent sur leurs branches nues, une dizaine de jours, du sud au nord ; le reste de l'année, ils sont verts. De même, l'érable à sucre et le
  tremble ne sont dorés qu'à l'automne, le cornouiller, le tamaris et le jacaranda ne sont en fleurs qu'à leur saison.

### L'herbe, les fleurs, les fruits et les bêtes

- **L'herbe** ne pousse plus sous cinq degrés : elle pâlit à mesure qu'il gèle, jusqu'à la paille. La soif la sèche aussi : la savane du Mali est jaune en mars et verte en
  septembre, la campagne de Rome jaunit en août. De près comme au loin.
- **Les fleurs** s'ouvrent chacune à sa saison, cinquante-sept sortes : la primevère de Zurich fin mars, le coquelicot en juin, l'aster en septembre, le camélia de Kyoto en
  janvier. La montagne et le nord resserrent ces dates autour de l'été, le midi les étale ; là où il n'y a pas d'hiver, elles suivent les pluies. Avant et après, il reste une
  touffe de feuilles ou un petit buisson vert, que le gel ou la soif sèche. Un coquelicot ne se cueille qu'ouvert. Sous un toit, les fleurs tiennent.
- **Les abeilles** ne visitent que les fleurs ouvertes, et restent à la ruche sous dix degrés.
- **Les fruits** ne sont mûrs qu'à leur saison, d'après les calendriers des récoltes : la cerise de Zurich en juin, sa pomme en septembre, la myrtille en août, la mandarine de Kyoto en
  décembre, la pomme de Tasmanie en mars. Avant, on voit la fleur puis le fruit vert ; après, une brindille nue. Hors saison, il n'y a rien à cueillir, et le renard n'en cherche
  pas. Sous l'équateur, il y en a toute l'année.
- **Les bêtes aussi** : sous douze degrés, plus de papillon, de lézard ni de serpent ; sous six, plus de grenouille ni d'escargot. L'hiver, l'ours, la marmotte et le hérisson
  dorment ; l'hirondelle, le coucou et le colibri sont partis au midi. Le renard, le rouge-gorge et le cerf restent.
- **La mini-carte** peint ce que l'on voit : neige, herbe pâle, arbres roux ou nus. Elle garde l'allure du jour où l'on y est passé.
- **Un vert reste vert** : la teinte d'un pays froid rendait ses érables bleus, celle d'une savane ses acacias beiges en pleines pluies.

Pas encore : la neige ne se tasse pas sous les pas, aucune avalanche ne part d'elle seule, et la mer ne gèle pas avec la saison (décision de Louis, 08).

## 6. Ce qui reste

Trouvé par l'audit, pas encore fait :

| Ce qui n'est pas encore vrai | Ce qu'il faudrait |
|---|---|
| Une blessure ne saigne pas, un os ne casse pas | hémorragie, fracture, bandage, attelle |
| Une galerie sans étais ne s'effondre jamais | la portée de chaque roche, et des étais |
| On creuse la roche en quelques secondes | les vraies heures : un mètre cube de granite au pic en prend plusieurs |
| On marche à 4,3 m/s et l'on court à 5,6 | 1,4 m/s au pas, 3 à 6 en courant, selon la fatigue et la charge |

# 04. Le vivant : bêtes, cultures, créatures (lots V)

## 1. Ce qui pousse ici, et ce qui pousse là-bas

Aujourd'hui, aucune culture ne dépend du climat : le riz pousse dans les dunes comme dans la neige. C'est la règle neuve la plus importante de ce plan, car elle sert à tous les pays à venir.

**La règle.** Chaque culture a une plage de température et une humidité. Chaque contrée a déjà les siennes (`shared/src/pays.rs:254` et `:277`). On compare, et il y a trois réponses.

| Réponse | Effet | Ce que voit le joueur |
|---|---|---|
| Elle s'y plaît | pousse normale | un beau vert |
| Elle survit | quatre fois plus lent | des feuilles pâles |
| Elle ne prend pas | elle ne pousse pas, la graine n'est pas perdue | « La terre est trop froide » |

**Trois exceptions utiles.**

- **La serre.** Sous un toit de verre, avec une source de chaleur, tout se plaît partout.
- **Les cultures actuelles au Japon ne changent pas** : elles gardent leur vitesse partout dans ce pays. Seul un pays neuf applique la plage.
- **L'engrais** accélère, mais ne sauve pas une culture qui ne prend pas.

Au survol, une graine dit où elle se plaît : « Aime la chaleur et l'eau ».

### Les cultures américaines

| Culture | D'où elle vient vraiment | Se plaît au Japon du jeu ? |
|---|---|---|
| Courge, tournesol | domestiqués dans l'est de l'Amérique du Nord ([étude](https://pmc.ncbi.nlm.nih.gov/articles/PMC2666091)) | oui |
| Topinambour | est de l'Amérique du Nord | oui, presque partout |
| Maïs | venu du Mexique il y a longtemps, répandu vers l'an 900 ([source](https://en.wikipedia.org/wiki/Eastern_Agricultural_Complex)) | oui, sauf dans la neige |
| Haricot grimpant | venu du Mexique | oui, sur un tuteur ou sur le maïs |
| Manoomin (riz sauvage) | lacs du nord ; nourriture sacrée des Ojibwés ([MNHS](https://www.mnhs.org/mnopedia/search/index/thing/wild-rice-and-ojibwe)) | **non** : il reste dans ses lacs. On le récolte en canoë |
| Canneberge | tourbières ; cultivée au cap Cod depuis 1816 | marais frais seulement |
| Myrtille | sols acides du nord et de l'est | forêts de cèdres, lentement |
| Pacanier | vallée du Mississippi | contrées chaudes, longtemps à pousser |
| Érable à sucre | nord-est | oui, mais il ne coule que dans le froid |
| Blé, pommier | apportés d'Europe | oui |
| Coton | le coton du sud est une plante d'Amérique | contrées chaudes |
| Tomate, piment, arachide, patate douce, avocat | venus d'Amérique du Sud, du Mexique ou des Antilles | contrées chaudes |
| Gombo | venu d'Afrique, avec ceux qu'on y avait réduits en esclavage ([James Beard Foundation](https://www.jamesbeard.org/blog/the-african-roots-of-the-food-on-your-plate)) | contrées chaudes et humides |

Dix-neuf cultures. Le jeu dit la vraie origine de chacune dans le carnet de route ([fiche 05](05-peuples.md)).

### Les cultures japonaises aux USA

| Culture | Aux USA | L'histoire vraie |
|---|---|---|
| Riz | bayou, basses terres du Golfe, vallée centrale | le riz de Caroline doit tout au savoir-faire d'Afrique de l'Ouest ([NPS](https://www.nps.gov/ethnography/aah/aaheritage/lowcountryd.htm)) |
| Soja | plaines et forêts de l'est : il y pousse même **mieux** qu'au Japon | arrivé en Géorgie en 1765 ([Georgia Encyclopedia](https://www.georgiaencyclopedia.org/articles/business-economy/soybeans/)) |
| Sakura | côte atlantique | 3 020 cerisiers de Tokyo plantés à Washington à partir de 1912 ; l'Amérique renvoie des cornouillers en 1915 ([NPS](https://www.nps.gov/subjects/cherryblossom/history-of-the-cherry-trees.htm)) |
| Thé | pinède et Appalaches du sud, lentement | |
| Daikon, kabu, kabocha | presque partout | |
| Bambou | sud chaud et humide | |

**Deux plantes à ajouter au Japon, parce qu'elles ont voyagé :**

- **Le mikan satsuma**, parti en Floride en 1876 ([UF/IFAS](https://ask.ifas.ufl.edu/publication/CH116)). Il prospère au bord du Golfe.
- **Le kuzu**, présenté à Philadelphie en 1876 ([Georgia Encyclopedia](https://www.georgiaencyclopedia.org/articles/geography-environment/kudzu/)). Sage au Japon, il **envahit** le sud des USA : il grimpe aux arbres et aux murs, une case à la fois. Les chèvres le mangent. ★ Il s'arrête à 32 blocs de sa racine et ne pousse jamais sur un coffre ni devant une porte.

**Les Trois Sœurs.** Maïs, haricot et courge plantés côte à côte poussent une fois et demie plus vite. C'est une vraie technique de peuples d'Amérique du Nord.

## 2. Les bêtes

Le Japon du jeu élève le cerf, le tanuki, le sanglier et la grue. Les USA ont leurs propres bêtes.

| Milieu | Bêtes | Ce qu'elles apportent |
|---|---|---|
| **Ferme** | vache à longues cornes, cochon, mouton, poule, dindon | lait, cuir, lard, laine, œufs |
| **Plaines** | **bison**, antilope pronghorn, chien de prairie, coyote, mustang | le bison vit en grands troupeaux qui migrent ; il charge si on l'approche |
| **Forêts de l'est** | cerf de Virginie, ours noir, raton laveur, opossum, moufette, dindon sauvage | le raton ouvre les coffres mal fermés ; la moufette asperge ; l'opossum fait le mort |
| **Eaux douces** | castor, alligator, tortue happeuse, poisson-chat, achigan | le castor bâtit de vrais barrages |
| **Montagnes** | grizzly, wapiti, orignal, mouflon, puma, pygargue | l'orignal est énorme et têtu |
| **Déserts** | crotale, tatou, grand géocoucou, condor, tortue du désert | le crotale sonne avant de mordre : écouter suffit |
| **Côtes** | homard, crabe bleu, loutre de mer, lamantin, baleine, otarie | la loutre ouvre ses coquillages sur son ventre |
| **Petits** | luciole, papillon monarque, colibri | le monarque migre du nord au sud |

Environ quarante bêtes. Six idées qui donnent de la vie :

1. **Le bison peut disparaître.** En vrai, ils sont passés d'environ trente millions à moins de mille vers 1889 ([NPS](https://www.nps.gov/subjects/bison/people.htm)). Dans le jeu, un troupeau trop chassé ne revient plus dans la région, sauf si l'on relâche des bisons élevés. Des nations le font aujourd'hui pour de vrai.
2. **Chaque pays garde ses sauvages.** Le bison ou le puma n'apparaissent jamais seuls au Japon.
3. **L'élevage voyage.** On peut emmener une vache au Japon par le portail, l'y élever, et rapporter des tanuki en Amérique.
4. **Certaines bêtes souffrent hors de leur climat.** Elles vivent, mais ne font pas de petits. L'orignal s'ennuie dans les dunes.
5. **Le mustang est un uma.** Même race, autres robes : un poulain peut naître des deux.
6. **L'abeille** reste la mitsubachi. Elle a vraiment été amenée en Amérique.

## 3. Les créatures de légende

L'Amérique a ses yōkai : les récits des bûcherons, des marins et des cow-boys. Ils remplacent les oni et les yūrei du Japon. La plupart reprennent le comportement d'une créature déjà programmée.

| Créature | D'où elle vient | En jeu |
|---|---|---|
| **Épouvantail** | champs | le monstre courant des nuits ; craint le feu, se tient immobile le jour |
| **Hors-la-loi fantôme** | villes abandonnées | tire à l'arbalète, recule, en bande de trois |
| **Cavalier sans tête** | *Sleepy Hollow*, 1820, domaine public ([Gutenberg](https://www.gutenberg.org/ebooks/41)) | chasse les voyageurs la nuit ; un pont couvert l'arrête |
| **Diable du New Jersey** | pinèdes, légende de 1735 ([source](https://en.wikipedia.org/wiki/Jersey_Devil)) | vole, crie, vole la nourriture |
| **Jackalope** | plaines | un lièvre à bois ; imite la voix des joueurs dans le chat proche |
| **Squonk** | récit de 1910 | si laid qu'il pleure ; attrapé, il fond en larmes. Ses larmes font un remède |
| **Hidebehind** | bûcherons | on ne le voit jamais de face : il se cache derrière un arbre dès qu'on se tourne |
| **Splintercat** | bûcherons | fracasse les arbres creux, ouvre les nids d'abeilles |
| **Cactus cat** | désert | ouvre les cactus, boit, danse la nuit |
| **Hugag** | Grands Lacs | ne sait pas se coucher : il dort contre les arbres. Pacifique |
| **Wampus** | Appalaches | félin à six pattes, saute deux fois |
| **Snallygaster** | Maryland | dragon-oiseau à bec de métal |
| **Bigfoot** | forêts du Nord-Ouest | fuit toujours ; laisse des empreintes. Le photographier à la longue-vue est un exploit |
| **Mothman** | vallée de l'Ohio | apparaît la veille d'une tempête ; ne frappe pas, avertit |
| **Mineur fantôme** | mines d'or | trois coups dans la roche : un éboulement, ou un filon |
| **Feux des marais** | bayou | des lueurs qui égarent |
| **Automate d'acier** | villes 1930 | garde les coffres des banques |
| **Baleine blanche** | *Moby-Dick*, 1851, domaine public ([Gutenberg](https://www.gutenberg.org/ebooks/2701)) | le boss des mers |
| **Le Marteau à vapeur** | légende de John Henry | le boss des montagnes : une machine folle au fond d'un tunnel |

Les bêtes des bûcherons viennent du livre de William T. Cox (1910), dans le domaine public ([source](https://en.wikipedia.org/wiki/Fearsome_critters)). Le Mothman date de 1966 : c'est un récit populaire moderne, hors de l'époque choisie. Il reste facultatif.

**Si le monde Astral se fait**, ces créatures suivront la même règle que les yōkai : elles passeront dans l'Astral du pays.

**Ce qu'on laisse de côté, exprès.**

- **Le skinwalker, le wendigo, les katsinas, l'Oiseau-tonnerre.** Ce sont des croyances vivantes, pas des monstres. Des Navajos demandent qu'on ne parle pas du premier ([source](https://en.wikipedia.org/wiki/Skin-walker)) ; les Hopis refusent l'usage commercial des katsinas ([source](https://jan.ucc.nau.edu/hcpo-p/intellectPropRights.html)).
- **Le Hodag.** Son image actuelle est une marque déposée ([WXPR](https://www.wxpr.org/post/trademarking-hodag-leaves-questions-common-council)).

## 4. Les lots

| Lot | Ce qu'on fait | Dépend de | C'est fini quand |
|---|---|---|---|
| **V1** | La table des climats et la règle à trois réponses | T1 | chaque culture a un essai par réponse ; rien ne change au Japon |
| **V2** | La serre | V1 | un riz pousse en Alaska sous verre |
| **V3** | Les champs : maïs, haricot, courge, blé, coton, tournesol, topinambour, et les Trois Sœurs | V1, L2 | semis, pousse, récolte, engrais |
| **V4** | Les vergers et les baies : pommier, pacanier, avocat, myrtille, canneberge | V1, T5 | idem |
| **V5** | Les cultures du sud : tomate, piment, gombo, arachide, patate douce | V1 | idem |
| **V6** | Le manoomin récolté en canoë, et la sève d'érable | V1, T10 | les deux gestes marchent à deux joueurs |
| **V7** | Le mikan et le kuzu au Japon ; le kuzu envahissant aux USA | V1 | le kuzu ne bloque jamais une porte |
| **V8** | Les cinq bêtes de ferme | L3 | lait, laine, œufs, petits ; elles passent le portail |
| **V9** | Les troupeaux de bisons : migration, charge, disparition et retour | L3, T4 | deux cents bisons sans ralentir le serveur |
| **V10** | Les bêtes des forêts et des plaines | L3 | chaque bête a son modèle, ses sons, ses gestes |
| **V11** | Les bêtes des montagnes et des déserts | L3 | idem |
| **V12** | Les bêtes de l'eau et des côtes, barrages de castors compris | L3, T10 | idem |
| **V13** | Les petits : lucioles, monarques, colibris | L3 | idem |
| **V14** | Climat des bêtes : où elles font des petits | V1, V8 | l'essai du bison dans les dunes |
| **V15** | Les naissances de nuit : épouvantail, hors-la-loi, feux des marais, mineur | L3, P8 | une nuit aux USA est aussi dangereuse qu'au Japon, à mesure égale |
| **V16** | Les bêtes des bûcherons : sept créatures | V15 | chacune se comporte comme son récit |
| **V17** | Les rares : Cavalier, Diable du New Jersey, Bigfoot, Snallygaster, automate d'acier, et le Mothman s'il est gardé | V15 | idem |
| **V18** | Boss : la Baleine blanche | V12 | un combat seul ou à plusieurs |
| **V19** | Boss : le Marteau à vapeur | T9 | idem ; sa défaite donne le marteau de John Henry |

**Les choix faits en programmant (V1, V3, V8, V9 et V15) :**

- Un climat est une température et une humidité. Une culture s'y **plaît** (vitesse entière), y **survit** (quatre fois plus lente) ou n'y **prend pas** (la graine reste en main). Au Japon, toute culture japonaise se plaît partout, comme avant.
- Le bison charge qui le frappe, et qui l'approche à moins de 4 blocs et demi les mains vides. Une région de 512 blocs de côté perd ses troupeaux après 24 bêtes tuées ; quatre bisons nés d'un élevage les font revenir.
- Les bêtes de ferme naissent sur leur terre, jamais seules au Japon ; elles passent le portail en laisse.
- L'épouvantail fuit le feu, les torches et qui en tient une. Le mineur fantôme ne montre un filon qu'une fois toutes les cinq minutes par joueur.
- Une nuit mesurée sur le même temps : 41 monstres au Japon, 40 aux USA. Deux cents bisons coûtent une milliseconde par tick.

**Les choix faits en programmant (V2, V4 à V7 et V10 à V14) :**

- Une serre est un toit de verre à dix blocs au plus au-dessus de la plante, et de quoi chauffer à moins de huit blocs : lave, feu, foyer, four allumé. Toute culture s'y plaît, sauf le manoomin, qui veut son lac.
- Le pommier, le pacanier, l'avocatier et le mikan portent des fruits sur la branche. On les cueille à la main, et ils repoussent.
- La sève d'érable : un seau vide sur un tronc, dans le froid. La même entaille redonne après une demi-journée.
- Le kuzu s'arrête à 3 blocs de sa racine au Japon, et à 32 aux USA. Il ne couvre ni coffre, ni porte, ni panneau. Les chèvres le mangent.
- Trente-cinq espèces sauvages, chacune avec son modèle. Elles empruntent leurs cris aux bêtes du jeu, à une autre hauteur, en attendant leurs propres sons.
- Aucune n'attaque sans prévenir. Le crotale sonne, la moufette lève la queue, l'orignal et le grizzly ne chargent que de près. Le puma ne vient que la nuit, et renonce si on le regarde en face. En mode paisible, aucune n'attaque.
- Le raton laveur prend une chose à manger dans un coffre, la nuit. Un bloc posé sur le coffre l'en empêche.
- Le castor barre les ruisseaux étroits. La règle qui interdit aux créatures d'abîmer le monde l'arrête aussi.
- Hors de son climat, une bête mange et vit, mais ne fait pas de petits. Un message dit pourquoi.
- Le mustang est l'uma du jeu, avec d'autres robes. Aucune bête américaine ne naît seule au Japon.
- Aux USA, une bête naît aussi dans les herbes que l'on traverse, et un morceau de terre neuf sur dix reçoit un troupeau, comme au Japon. Avant cette étape, la prairie restait presque vide : les deux règles manquaient. Un essai peuple cinq contrées et compte.

**Les choix faits en programmant (V16 à V19) :**

- Seize créatures de légende et deux boss. Chacune suit son conte : le jackalope répète ce qu'on dit, le squonk fond en larmes, le hidebehind ne se montre jamais de face, le hugag tombe si l'on coupe l'arbre où il dort.
- Aucun monstre n'est inventé à partir d'une croyance des nations : ni skinwalker, ni wendigo, ni katsina, ni oiseau-tonnerre. Le Hodag reste dehors : il est la marque d'une ville.
- Le Cavalier sans tête ne passe pas un pont couvert. Le Bigfoot fuit toujours. L'homme-papillon ne frappe jamais : il paraît la veille d'un orage.
- La Baleine blanche monte certaines nuits sous les bateaux, en haute mer. Après chaque coup elle reste à la surface : c'est là qu'elle est fragile.
- Le Marteau à vapeur attend au fond du tunnel de John Henry. On saute par-dessus son coup, on tourne autour de sa vapeur, on le laisse foncer dans un mur.
- La cuirasse des deux boss s'épaissit de moitié par joueur de plus. Chaque joueur qui s'est battu reçoit l'objet de légende, une seule fois.

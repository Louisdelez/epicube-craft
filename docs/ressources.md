# Modifier les ressources

Textures, modèles et sons se modifient sans toucher au code.

## Textures et modèles

Par défaut, le jeu fabrique ses textures et ses modèles au démarrage. Pour les modifier :

1. **Paramètres → Exporter** (ou `epicube-craft --export-assets`). Le jeu écrit le dossier `assets/`.
2. Modifiez les fichiers.
3. **Paramètres → Recharger**, ou relancez le jeu.

Pour partager vos textures ou en changer d'un clic, faites-en plutôt un [pack de ressources](#packs-de-ressources).

Au lancement, les fichiers présents dans `assets/` remplacent ce que le jeu aurait fabriqué. Supprimez le dossier pour revenir à l'origine. Le dépôt n'en contient pas : un export ancien masquerait les textures et les modèles ajoutés depuis (c'est arrivé à la bibliothèque, à l'enclume et au bokken).

| Fichier | Contenu | Outil |
|---|---|---|
| `assets/textures/atlas.png` | toutes les textures du jeu, dans une image de 2048 × 6144 (trois pages ; celle du milieu, réservée aux mods, reste vide) ; un fichier de 2048 × 2048 d'avant la troisième page est encore lu | éditeur d'images |
| `assets/models/<nom>.bbmodel` | créatures, joueur, chariot, villageois | [Blockbench](https://www.blockbench.net) |
| `assets/items/<numéro>_<nom>.bbmodel` | un modèle 3D par objet | Blockbench |

### L'atlas

Les blocs occupent des tuiles de 64 × 64 pixels, dessinées en 32 × 32 puis doublées. Un atlas deux fois plus grand (4096 de large) se lit aussi : ses tuiles de 128 × 128 s'affichent telles quelles au réglage [128 × 128](#résolution-des-textures), et réduites de moitié aux autres. Le filtrage est au plus proche voisin : gardez des pixels francs. Chaque modèle de créature a sa case de 256 × 256 ; chaque objet, une case de 96 × 96. Une tuile laissée entièrement transparente dans `atlas.png` garde le dessin du jeu : un atlas exporté avant l'arrivée d'un bloc ne l'efface pas.

### Les modèles

- Les fichiers `.bbmodel` embarquent leur texture ; elle est recopiée dans l'atlas au chargement.
- Seuls les cubes sont lus, avec leur rotation et leur pivot.
- Créatures : un cube dont le nom commence par `jambe_a` ou `jambe_b` se balance en marchant, autour de son pivot.
- Objets : le numéro en tête du nom de fichier désigne l'objet, ne le changez pas. **L'icône d'inventaire est redessinée d'après le modèle** : ce qu'on voit dans les cases est ce qu'on tient en main.
- Les blocs minces (rails, pousses, lanternes) n'ont pas de modèle : leur dessin de l'atlas reçoit un peu d'épaisseur.

## Textures

**Paramètres → Textures** règle l'aspect des blocs, en deux onglets : *Textures* et *Lumière et eau*. Tout s'applique aussitôt, sauf le passage au 128 × 128 ou son abandon, qui attendent le prochain lancement.

### Résolution des textures

Le jeu dessine ses blocs en 32 × 32. Le réglage *Résolution* en tire quatre niveaux :

| Niveau | Ce qu'on voit | Mémoire graphique |
|---|---|---|
| 16 × 16 | les blocs courants sont redessinés à cette taille, comme les jeux de blocs d'origine ; pour les autres, chaque carré de deux pixels du dessin devient un seul pixel, pris parmi ses couleurs | comme le 32 |
| 32 × 32 | le dessin du jeu, tel quel | environ 200 Mo |
| 64 × 64 | les blocs courants sont redessinés à cette taille (voir plus bas) ; les autres gardent leur dessin de 32, agrandi au pixel près. Réglage des ordinateurs | comme le 32 |
| 128 × 128 | les mêmes dessins, plus fins encore, dans un atlas deux fois plus grand ; les packs dessinés en 128 s'y affichent en entier | environ 800 Mo |

Les blocs courants ne sont pas agrandis mais **redessinés** à la résolution choisie, en pixel art : une petite gamme de tons par matière, des amas plutôt que des pixels isolés, jamais le ton le plus sombre contre le plus clair, la lumière en haut à gauche, et des tuiles qui se raccordent d'un bloc à l'autre, même tournées. Ce sont l'herbe (dessus et flanc), la terre, la pierre et ses cousines (ardoise, basalte, obsidienne, roche des abysses...), les pavés, le sable, le gravier, la neige, le bois de chaque essence (écorce, cernes, planches), les feuillages, tous les minerais, l'herbe haute, les fleurs, pousses et cultures, les champignons, la laine et ses teintes, les vitres shoji, les tuiles kawara, les briques des pierres, la glace, la terre labourée, l'argile et les terres cuites (raku, shikkui), le tatami, l'eau, la lave, le feu, le soleil et la lune. La même composition se retrouve à chaque résolution, plus fine à mesure qu'elle monte.

L'eau et la lave bougent : deux copies de leur tuile glissent l'une sur l'autre dans deux directions, et le pixel le plus clair des deux s'affiche. Les pixels restent nets ; les crêtes de l'eau se croisent, les veines de la lave coulent entre ses plaques. Chacun de ces dessins porte aussi sa vraie hauteur et ce qui brille (les pépites des minerais, les cristaux de la neige), qui servent au relief. Un pack qui redessine l'un de ces blocs l'emporte : son dessin s'affiche tel quel.

Le feu et l'onibi (le feu follet bleu) ont seize images, comme une bande d'animation : des langues de flamme qui montent et bouclent sans saut, une boucle par seconde. Elles occupent la rangée 26 de la quatrième page (tuiles 3904 à 3935) ; la première image sert aussi de tuile du bloc. En feu, ces mêmes flammes montent des deux coins du bas de l'écran.

Les particules sont de petits dessins de 16 × 16 points toujours tournés vers la caméra (rangée 27 de la quatrième page, tuiles 3936 et suivantes) : huit tailles de fumée (la particule passe de la plus grande à la plus petite en se dissipant), flammes, flamme bleue, lave, goutte, éclaboussure, bulle, cœurs, note, étincelle, tourbillon, feuille, pétale, glyphe, flocon, cendre. La plupart sont en gris et prennent la couleur de la particule, comme dans les jeux de blocs ; les éclats d'un bloc cassé montrent un quart de sa texture.

Les torches (lanterne de papier, bonbori de cuivre, lanterne d'onibi, lanterne hitodama) sont un bâton en volume de 2 × 10 × 2 points, à la façon des jeux de blocs : ses flancs lisent les colonnes 7 et 8 de leur tuile (la tête allumée, une bague laquée, le manche), son dessus la flamme. Au sol, elles tiennent aussi sur une palissade, un muret ou une cloison ; contre un mur, elles demandent un bloc plein et penchent de 22,5 degrés vers le dehors. Leur feu suit le fonctionnement de Minecraft (`TorchBlock.animateTick`, `FlameParticle`). Chaque fois que le tirage des cases autour du joueur tombe sur une torche, il lui donne une flamme et une fumée. Ce tirage porte sur 667 cases à 16 blocs et 667 à 32, avec `nextInt(r) − nextInt(r)` : les cases proches sortent bien plus souvent. La flamme naît au bout même du bâton, enfoncée dedans ; elle penche comme lui et ne bouge presque pas. Elle vit 12 à 44 ticks et mesure 0,1 à 0,2 de demi-côté, avant de rétrécir de moitié. Plusieurs flammes de tailles différentes se chevauchent ainsi et se renouvellent sans cesse. La fumée part du haut de la flamme et monte. Les créatures en feu portent aussi des flammes animées.

Seules les textures des blocs pleins, des dalles et des marches changent : les objets, l'interface, les créatures et les plantes gardent leur dessin. Le 128 × 128 n'est proposé que sur ordinateur ; si la carte graphique ne gère pas des textures de 4096 pixels, le jeu reste en 64 × 64.

### L'onglet Textures

- *Variantes des blocs* : les textures sans haut ni bas (terre, pierre, sable, gravier, herbe vue de dessus, neige, minerais, feuillages) tournent et se retournent d'un bloc à l'autre, selon leur position. Un sol ne répète plus le même motif.
- *Relief des blocs* : la force du relief. Chaque bosse s'incline selon la hauteur du dessin et s'éclaire ou s'assombrit selon la lumière : celle du soleil ou de la lune, d'où ils sont dans le ciel (le relief tourne avec la journée), ou celle des torches et des lanternes. Les points brillants (minerais, cristaux de neige) renvoient le soleil. Il s'efface avec la distance. Coupé par défaut : les blocs restent nets, comme dans les jeux de blocs ; le préréglage *fabuleux* l'allume.
- *Relief* (ordinateur) : *simple* incline la surface ; *profond* la creuse vraiment : vue de biais, une bosse cache ce qui est derrière elle (parallaxe), jusqu'à une trentaine de blocs ; *profond + ombres* ajoute les ombres des bosses dans les creux, du côté opposé à la lumière.
- *Ombres des coins* : assombrit les coins des blocs entourés d'autres blocs (il faut le *Lissage de la lumière*).
- *Aplats de lumière* : de 0 % (une lumière continue) à 100 % (des paliers francs, façon dessin animé).
- *Touffes d'herbe* : des brins en volume sur deux blocs d'herbe sur trois à l'air libre. Ils prennent la couleur du pays et se balancent au vent. Coupé par défaut.
- *Vitres raccordées* : deux vitres ou deux shoji de la même couleur côte à côte ne gardent qu'un cadre entre eux ; un mur de vitres se lit comme une seule baie.

### L'onglet Lumière et eau

- *Ombres du soleil* (ordinateur) : les arbres, les maisons, les falaises et les créatures font de l'ombre sur le sol, autour du joueur (70 blocs). Elle tourne avec le soleil, s'allonge le soir et vient de la lune la nuit. *Fines* : une carte d'ombre de 2048 pixels ; *très fines* : 4096.
- *Halo des lumières* (ordinateur) : la lave, les lanternes, les torches et les blocs lumineux rayonnent un peu autour d'eux.
- *Rayons du soleil* (ordinateur) : quand le soleil est à l'écran, ses rayons percent les feuillages et les reliefs.
- *Nuages en volume* (ordinateur) : une vraie couche de nuages, qu'on voit par en dessous, éclairée par le soleil (dorée au crépuscule), poussée par le vent ; ils remplacent les nuages plats. Coupés par défaut : ils coûtent cher aux petites cartes graphiques.
- *Eau* : *simple* ; *vagues et reflets* : la surface ondule, reflète le ciel (plus fort vu de biais) et renvoie l'éclat du soleil ; *profonde* (ordinateur) : l'eau s'assombrit et devient opaque à mesure que le fond s'éloigne, et une écume claire borde les rivages.
- *Ambiance des contrées* : chaque pays a sa lumière, chaude dans les déserts, froide dans la neige, plus douce sous la pluie ; le crépuscule dore, la nuit bleuit, sous terre les couleurs se ternissent. Le passage d'un pays à l'autre se fait en douceur.

Par défaut, tous ces effets sont coupés : le rendu reste net et stable, comme dans les jeux de blocs. Le *Préréglage graphique* *fabuleux* les allume tous sur ordinateur (relief profond, ombres du soleil, halo, rayons, nuages en volume, eau profonde, touffes d'herbe) ; *rapide* et *détaillé* les coupent. Les *Contours à l'encre*, qui cernaient les blocs de noir, sont eux aussi coupés par défaut.

Les faces d'un bloc ont aussi chacune leur ombre : l'est plus claire que l'ouest, le sud que le nord, le dessous le plus sombre.

## Packs de ressources

Un pack de ressources change les textures, les modèles et les sons du jeu sans toucher à votre dossier `assets/`, comme un pack de ressources de Minecraft. **Paramètres → Packs de ressources** les liste, chacun avec son interrupteur.

- Un pack allumé passe en tête de la liste. Le pack le plus haut l'emporte ; **Haut** et **Bas** changent l'ordre. Le dossier `assets/` passe encore par-dessus tous les packs.
- **Créer** fait un pack à partir des ressources du jeu (`packs/mon-pack/`) : chaque texture de bloc dans son fichier, déjà nommée, et les modèles des créatures. Retouchez les images, puis **Recharger**.
- **Ouvrir le dossier** ouvre `packs/`. Une archive `.zip` déposée là est décompressée dans un dossier de son nom au prochain passage sur la page.

Un modèle complet, à copier : [`modeles/pack-de-ressources`](../modeles/pack-de-ressources) (l'herbe, la terre, la pierre taillée, une pomme et un clic de menu).

```
packs/mon-pack/
  pack.json                   (facultatif) nom, version, auteur
  textures/blocs/<nom>.png    une texture de bloc par fichier
  textures/objets/<nom>.png   une icône d'objet par fichier
  textures/atlas.png          (facultatif) l'atlas entier, à sa taille ou deux fois plus grand (128 × 128)
  textures/relief.png         (facultatif) le relief des blocs, à la même taille que l'atlas
  models/<nom>.bbmodel        créatures, joueur...
  sons/sfx/<nom>.ogg          bruitages
  sons/ambiance/<nom>.ogg     ambiances
  sons/musique/<nom>.ogg      musiques
```

```json
{
  "id": "mon-pack",
  "name": "Mon pack",
  "version": "1.0.0",
  "author": "Moi",
  "description": "Mes textures pour Epicube Craft."
}
```

**Une texture par fichier.** `textures/blocs/<nom>.png` remplace une tuile du jeu. Son nom est celui de la tuile, en minuscules : `grass_top`, `grass_side`, `dirt`, `stone`, `cobble`, `sand`, `log_side`, `planks`, `coal_ore`, `diamond_ore`... La liste complète (372 noms) est la table `NAMES` de [`shared/src/blocks.rs`](../shared/src/blocks.rs). Le plus simple est de les obtenir tous par **Créer**. Dans `textures/objets/`, un objet se nomme aussi par son mot de la commande `/donner` (`pomme.png`, `diamant.png`).

L'image est carrée : 8, 16, 32, 64 ou 128 pixels de côté, ou plus (256, 512… jusqu'à 4096, en puissance de deux) : elle est alors réduite au 128, le plus fin que garde l'atlas, pour que la mémoire graphique des textures reste bornée (256 Mo sur une puce intégrée, 1 Go sur une carte graphique). Plus petite que la case de l'atlas (64), elle est agrandie au pixel près, sans flou : un pack en 16 × 16 garde ses pixels francs. En 128, elle s'affiche à pleine finesse au réglage [128 × 128](#résolution-des-textures), et réduite de moitié aux autres. Un nom inconnu ou une image de travers est signalé dans le journal (`... ignore`) et le reste du pack s'applique.

Les fichiers séparés passent par-dessus l'`atlas.png` du même pack. Un pack peut donc partir d'un atlas exporté et ne retoucher que quelques blocs à part.

**Les sons d'un pack.** Un fichier de `sons/sfx`, `sons/ambiance` ou `sons/musique` remplace le son du jeu du même nom, avec toutes ses variantes : `pas_herbe.ogg` (ou `pas_herbe_1.ogg`, `pas_herbe_2.ogg`...) remplace tous les `pas_herbe_<n>` du jeu. Les noms sont ceux du dossier `audio/` (voir [Sons](#sons)). Allumer ou éteindre un pack recharge les sons.

**Le relief d'un pack.** `textures/relief.png` suit la disposition de l'atlas, tuile pour tuile, et dit pour chaque pixel :

| Canal | Sens |
|---|---|
| rouge | la hauteur : 0 au fond d'un creux, 255 au sommet d'une bosse |
| vert | la brillance : 0 mat, 255 qui renvoie tout le soleil (métal, cristal, glace) |
| bleu | la lueur : ce qui rayonne au *Halo des lumières* (0 rien) |
| alpha | une tuile entièrement transparente garde le relief du jeu |

Sans `relief.png`, le relief des blocs redessinés par le jeu sert tel quel, et celui des autres se tire de la clarté du dessin.

Une case laissée transparente dans l'atlas laisse voir le pack d'en dessous, puis le dessin du jeu : un pack peut ne changer que quelques blocs. La bordure d'herbe du flanc des blocs d'herbe doit garder une opacité de 254 (et non 255) : c'est elle seule que la couleur du pays teinte.

## Sons

Le dossier `audio/` contient trois sous-dossiers. Les formats acceptés sont ogg, wav, mp3 et flac.

| Dossier | Règle de nommage |
|---|---|
| `audio/sfx/` | `<nom>_<n>` : les variantes d'un même nom sont tirées au hasard (`pas_herbe_1.ogg`, `pas_herbe_2.ogg`...) |
| `audio/ambiance/` | `<nom>` : boucles d'ambiance (`jour`, `nuit`, `grotte`, `vent`, `yomi`, `sous_eau`, `feu`, `eau`, `lave`) |
| `audio/musique/` | `<lieu>_<n>` : `menu`, `jour`, `ciel`, `yomi`, `boss`, `mort` |

Pour remplacer un son, déposez un fichier du même nom. Pour en ajouter, déposez une variante de plus (`pas_herbe_6.ogg`) ou un morceau de plus (`jour_7.ogg`) : ils sont pris en compte au lancement.

Les sources et licences des sons fournis sont dans [audio/CREDITS.md](../audio/CREDITS.md). Si vous redistribuez le jeu avec d'autres sons, vérifiez leur licence.

## Limites connues

- Les textures séparées couvrent les tuiles nommées (blocs, interface, particules) et les objets du jeu ; pour le reste de l'atlas (cases des modèles et des objets en 3D), il faut passer par `textures/atlas.png`.
- Les blocs que le jeu ne redessine pas encore (carreaux d'Arita, lanternes, tiges de bambou, roches de Yomi...) tirent leur relief de la clarté de leur dessin : c'est moins juste qu'une vraie hauteur. Un pack peut fournir la sienne dans `relief.png`.
- Les ombres du soleil, le halo, les rayons, les nuages en volume et l'eau profonde demandent une carte graphique d'ordinateur (Vulkan, Metal ou DirectX 12) : ils ne sont proposés ni sur téléphone, ni sur le web, ni avec le pilote OpenGL.
- Les sons d'un événement donné ne se choisissent pas par un fichier de configuration : c'est le nom du fichier qui fait le lien.

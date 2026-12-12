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

**Paramètres → Textures** règle l'aspect des blocs. Tout s'applique aussitôt, sauf le passage au 128 × 128 ou son abandon, qui attendent le prochain lancement.

### Résolution des textures

Le jeu dessine ses blocs en 32 × 32. Le réglage *Résolution* en tire quatre niveaux :

| Niveau | Ce qu'on voit | Mémoire graphique |
|---|---|---|
| 16 × 16 | chaque carré de deux pixels du dessin devient un seul pixel, pris parmi ses couleurs | comme le 32 |
| 32 × 32 | le dessin du jeu, tel quel (téléphones et web) | environ 200 Mo |
| 64 × 64 | chaque pixel du dessin se partage en quatre : un liseré clair du côté de la lumière (en haut à gauche), une ombre de l'autre, là où il dépasse ses voisins, et un grain fin. Réglage des ordinateurs | comme le 32 |
| 128 × 128 | le même relief en seize sous-pixels, dans un atlas deux fois plus grand ; les packs dessinés en 128 s'y affichent en entier | environ 800 Mo |

Seules les textures des blocs pleins, des dalles et des marches changent : les objets, l'interface, les créatures et les plantes gardent leur dessin. Le 128 × 128 n'est proposé que sur ordinateur ; si la carte graphique ne gère pas des textures de 4096 pixels, le jeu reste en 64 × 64.

### Les autres réglages

- *Variantes des blocs* : les textures sans haut ni bas (terre, pierre, sable, gravier, herbe vue de dessus, neige, minerais, feuillages) tournent et se retournent d'un bloc à l'autre, selon leur position. Un sol ne répète plus le même motif.
- *Relief des blocs* : la clarté de la texture sert de hauteur ; chaque bosse s'éclaire ou s'assombrit selon la lumière, qui vient d'en haut et un peu du sud-est. Il s'efface avec la distance. 60 % par défaut sur ordinateur, coupé sur téléphone et sur le web (il coûte deux lectures de texture de plus par pixel).
- *Ombres des coins* : assombrit les coins des blocs entourés d'autres blocs (il faut le *Lissage de la lumière*).
- *Aplats de lumière* : de 0 % (une lumière continue) à 100 % (des paliers francs, façon dessin animé).

Les faces d'un bloc ont aussi chacune leur ombre : l'est plus claire que l'ouest, le sud que le nord, le dessous le plus sombre.

## Packs de ressources

Un pack de ressources change les textures et les modèles du jeu sans toucher à votre dossier `assets/`. **Paramètres → Packs** les liste, chacun avec son interrupteur.

- Un pack allumé passe en tête de la liste. Le pack le plus haut l'emporte ; **Haut** et **Bas** changent l'ordre. Le dossier `assets/` passe encore par-dessus tous les packs.
- **Créer** fait un pack à partir des ressources du jeu (`packs/mon-pack/`) : retouchez son `textures/atlas.png`, puis **Recharger**.
- **Ouvrir le dossier** ouvre `packs/`. Une archive `.zip` déposée là est décompressée dans un dossier de son nom au prochain passage sur la page.

Un pack a la même forme que le dossier `assets/` :

```
packs/mon-pack/
  pack.json                (facultatif)
  textures/atlas.png       l'atlas exporté, à sa taille ou deux fois plus grand (128 × 128)
  models/<nom>.bbmodel     créatures, joueur...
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

Une case laissée transparente dans l'atlas laisse voir le pack d'en dessous, puis le dessin du jeu : un pack peut ne changer que quelques blocs. La bordure d'herbe du flanc des blocs d'herbe doit garder une opacité de 254 (et non 255) : c'est elle seule que la couleur du pays teinte.

Les packs ne sont pas disponibles dans la version web.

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

- L'atlas est un fichier unique : deux modifications faites séparément ne se fusionnent pas toutes seules (deux packs, eux, se superposent case par case).
- Le relief des niveaux 64 et 128 se calcule à partir du dessin : il ne remplace pas une texture vraiment peinte à cette taille.
- Les sons d'un événement donné ne se choisissent pas par un fichier de configuration : c'est le nom du fichier qui fait le lien.

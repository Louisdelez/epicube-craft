# Extensions

Une extension change seulement l'expérience du joueur, chez lui : elle affiche, éclaire, avertit. Elle ne touche ni au monde ni aux règles, le serveur n'en sait rien, et elle marche dans toutes les parties, en solo comme en ligne. C'est l'équivalent des mods « côté client » de Minecraft (mini-cartes, compteurs, vision nocturne...).

Ce n'est pas un [mod](mods.md) : un mod ajoute du contenu au jeu (blocs, objets, créatures, règles) et le serveur l'envoie à ses joueurs. Une extension reste sur l'ordinateur de celui qui l'a installée.

## Les gérer

**Paramètres → Extensions** (depuis l'écran titre ou en pause) :

- **Mes extensions** : celles du jeu et celles du dossier `extensions`, chacune avec son interrupteur. Le choix est gardé dans `epicube-craft.cfg` (lignes `extension_<id>=0` ou `1`). La roue à gauche de l'interrupteur ouvre ses réglages : la taille pour toutes celles qui dessinent, et ceux de chaque extension du jeu (voir le tableau) ; *Par défaut* les remet à l'origine. Ils sont gardés au même endroit (lignes `reglage_<id>.<réglage>=<valeur>`), seulement quand ils diffèrent de l'origine.
- **Bibliothèque** : les extensions publiées sur Epicube Hub. *Installer*, *Mettre à jour* ; une extension téléchargée se supprime de *Mes extensions*.
- **Créer** : écrit une extension neuve, `extensions/mon-extension`, avec un exemple, et ouvre son dossier.
- **Ouvrir le dossier**, **Recharger** : après avoir déposé ou modifié une extension à la main.

## Les extensions du jeu

| Extension | Où | Ce qu'elle fait | Réglages (roue) | D'origine |
|---|---|---|---|---|
| Boussole | en haut, au milieu | le cap, les points cardinaux (N, NE, E...), les degrés ; les barres de boss descendent dessous | taille, cap en degrés | allumée |
| Mini-carte | en haut, à droite, sous le bouton *Amis* | les blocs autour de soi vus du ciel, nord en haut, avec l'ombre du relief et la couleur des pays ; sous terre, la grotte autour de soi ; les joueurs en blanc, les créatures hostiles en rouge ; la position dessous. Les notifications (exploits, recettes, conseils) se rangent sous elle | taille (50 à 200 %), portée (32 à 128 blocs), coordonnées, créatures hostiles | allumée |
| Images par seconde et ping | en haut, à gauche | les images par seconde et la latence avec le serveur (ms), en vert, jaune ou rouge ; cachées quand F3 est ouvert | taille, ping | allumée |
| Vision nocturne | partout | on voit comme en plein jour, la nuit, sous terre, dans le Yomi ; la touche **N** (Contrôles → « Vision nocturne ») l'allume et l'éteint | intensité (25 à 100 %) | éteinte |
| Équipement | en bas, à droite | l'armure portée en colonne (tête en haut), puis l'objet tenu et celui de la main gauche ; pour ce qui s'use, les blocs ou les coups qui restent sur le total (`245/250`), du vert au rouge ; pour le reste, combien on en porte | taille, objet tenu | allumée |

Une extension installée a le réglage de taille : son script dessine à cette échelle, et `draw.screen()` donne la taille de l'écran en conséquence.

## Écrire une extension

```text
mon-extension/
  extension.json   identité de l'extension
  extension.lua    ce qu'elle fait à l'écran
```

On la laisse en dossier dans `extensions` pendant qu'on l'écrit ; pour la distribuer, on zippe le dossier (`mon-extension.zip`). Une extension pèse 4 Mo au plus.

`extension.json` :

```json
{
  "id": "mon-extension",
  "name": "Mon extension",
  "version": "1.0.0",
  "description": "Ce que fait l'extension, en une phrase.",
  "author": "Moi"
}
```

`id` : minuscules, chiffres et tirets, de 2 à 32 caractères, et pas le nom d'une extension du jeu.

`extension.lua` est un script d'écran, du même Lua que le `client.lua` des mods, avec en plus ce que voit le joueur. Les coordonnées sont en points d'interface (l'écran fait `draw.screen()` points).

| Événement | Reçoit |
|---|---|
| `hud` | rien, à chaque image : on y dessine |
| `key` | le nom de la touche enfoncée en jeu (`KeyK`, `Digit1`, `F7`...) |

| Fonction | Rôle |
|---|---|
| `on(événement, fonction)` | écoute un événement |
| `draw.text(x, y, texte, r, g, b, a)`, `draw.rect(x, y, l, h, r, g, b, a)` | écrit, peint un rectangle (couleurs de 0 à 1) |
| `draw.icon(x, y, taille, objet)` | l'icône d'un objet, par son mot (`diamant`) ou son numéro |
| `draw.screen()`, `draw.text_width(texte)` | la taille de l'écran, la largeur d'un texte |
| `sound.play(son, volume)` | un bruitage du jeu |
| `chat(texte)` | écrit dans son propre chat |
| `print(...)` | écrit dans le journal du jeu |
| `player.pos()` | x, y, z |
| `player.health()` | vie, vie maximale |
| `player.food()` | faim, de 0 à 20 |
| `player.look()` | cap en degrés (0 nord, 90 est), inclinaison |
| `player.held()` | l'objet tenu : nom, nombre, usure restante, usure neuve (0 s'il ne s'use pas), numéro ; `nil` main vide |
| `player.armor(i)` | la pièce d'armure `i` (1 tête, 2 torse, 3 jambes, 4 pieds), comme `player.held()` |
| `game.fps()`, `game.ping()` | images par seconde, latence en ms |
| `game.time()` | l'heure du jeu, de 0 à 24 |
| `game.dimension()`, `game.mode()` | le monde (0 surface, 1 Yomi, 2 Takamagahara), le mode de jeu |

Un exemple complet : [`exemples/extensions/barre-de-vie`](../exemples/extensions/barre-de-vie). Pour l'essayer, copiez son dossier dans `extensions`, puis **Recharger**.

## Publier

La bibliothèque lit `GET /api/games/epicube-craft/extensions` sur Epicube Hub (même forme que la liste des mods : `slug`, `name`, `description`, `author`, `version`, `size_bytes`, `sha256`) et télécharge `/api/games/epicube-craft/extensions/<id>/download`. Tant que le Hub ne propose pas ces adresses, l'onglet le dit et le reste marche.

## Limites

- Une extension dessine et lit ; elle ne peut rien envoyer au serveur ni changer le monde.
- Les images (`draw.image`) des mods ne sont pas offertes aux extensions.
- Chaque événement a 10 ms ; une extension qui en prend plus est interrompue et son erreur écrite dans le journal.

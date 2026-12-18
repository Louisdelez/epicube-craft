# Extensions

Une extension change seulement l'expérience du joueur, chez lui : elle affiche, éclaire, avertit. Elle ne touche ni au monde ni aux règles, le serveur n'en sait rien, et elle marche dans toutes les parties, en solo comme en ligne. C'est l'équivalent des mods « côté client » de Minecraft (mini-cartes, compteurs, vision nocturne...). Elle s'écrit en Go, ou en Rust pour les cas exigeants ; la vue d'ensemble est dans [Modifier le jeu](modifier-le-jeu.md).

Ce n'est pas un [mod](mods.md) : un mod ajoute du contenu au jeu (blocs, objets, créatures, règles) et le serveur l'envoie à ses joueurs. Une extension reste sur l'ordinateur de celui qui l'a installée.

## Les gérer

**Paramètres → Extensions** (depuis l'écran titre ou en pause) :

- **Mes extensions** : celles du jeu et celles du dossier `extensions`, chacune avec son interrupteur. Le choix est gardé dans `epicube-craft.cfg` (lignes `extension_<id>=0` ou `1`). La roue à gauche de l'interrupteur ouvre ses réglages : la taille pour toutes celles qui dessinent, et ceux de chaque extension du jeu (voir le tableau) ; *Par défaut* les remet à l'origine. Ils sont gardés au même endroit (lignes `reglage_<id>.<réglage>=<valeur>`), seulement quand ils diffèrent de l'origine.
- **Bibliothèque** : les extensions publiées sur Epicube Hub. *Installer*, *Mettre à jour* ; une extension téléchargée se supprime de *Mes extensions*.
- **Créer** : écrit une extension neuve en Go, `extensions/mon-extension`, à partir du modèle, et ouvre son dossier.
- **Ouvrir le dossier**, **Recharger** : après avoir déposé ou modifié une extension à la main.

## Les extensions du jeu

| Extension | Où | Ce qu'elle fait | Réglages (roue) | D'origine |
|---|---|---|---|---|
| Boussole | en haut, au milieu | le cap, les points cardinaux (N, NE, E...), les degrés ; les barres de boss descendent dessous | taille, cap en degrés | allumée |
| Mini-carte | en haut, à droite, sous le bouton *Amis* | les blocs autour de soi vus du ciel, nord en haut, avec l'ombre du relief et la couleur des pays ; sous terre, la grotte autour de soi ; les joueurs en blanc, les créatures hostiles en rouge ; la position dessous. Les notifications (exploits, recettes, conseils) se rangent sous elle | taille (50 à 200 %), portée (32 à 128 blocs), coordonnées, créatures hostiles | allumée |
| Images par seconde et ping | en haut, à gauche | les images par seconde et la latence avec le serveur (ms), en vert, jaune ou rouge ; cachées quand F3 est ouvert | taille, ping | allumée |
| Vision nocturne | partout | on voit comme en plein jour, la nuit, sous terre, dans le Yomi ; la touche **N** (Contrôles → « Vision nocturne ») l'allume et l'éteint | intensité (25 à 100 %) | éteinte |
| Équipement | en bas, à droite | l'armure portée en colonne (tête en haut), puis l'objet tenu et celui de la main gauche ; pour ce qui s'use, les blocs ou les coups qui restent sur le total (`245/250`), du vert au rouge ; pour le reste, combien on en porte | taille, objet tenu | allumée |

Toute extension a le réglage de taille (sauf si son `extension.json` dit `"taille": false`) : elle dessine à cette échelle, et `client.Screen()` donne la taille de l'écran en conséquence.

Les cinq extensions du jeu sont elles-mêmes écrites en Go, dans [`extensions-du-jeu`](../extensions-du-jeu) : de bons exemples, de la boussole (une cinquantaine de lignes) à la mini-carte.

Pour la suite, le [plan des extensions](plan-extensions.md) reprend les 100 mods client de Minecraft qui ajoutent de la jouabilité. Il dit ce qu'il faut ajouter au kit pour les recréer, et dans quel ordre.

## Écrire une extension en Go

Le plus simple : **Paramètres → Extensions → Créer** écrit `extensions/mon-extension` à partir du modèle [`modeles/extension-go`](../modeles/extension-go), et ouvre son dossier. Modifiez `main.go`, lancez `construire.sh` (ou `construire.bat`) pour refaire `extension.wasm`, puis **Recharger**. Il faut [Go](https://go.dev/dl/) 1.24 ou plus.

```text
mon-extension/
  extension.json   identité et réglages de l'extension
  extension.wasm   le programme
  main.go          les sources
```

On la laisse en dossier dans `extensions` pendant qu'on l'écrit ; pour la distribuer, on zippe le dossier (`mon-extension.zip`). Une extension pèse 8 Mo au plus.

`extension.json` :

```json
{
  "id": "mon-extension",
  "name": "Mon extension",
  "version": "1.0.0",
  "description": "Ce que fait l'extension, en une phrase.",
  "author": "Moi",
  "reglages": [
    {"cle": "portee", "nom": "Portée", "type": "nombre", "defaut": 64, "min": 32, "max": 128, "pas": 16, "unite": " blocs"},
    {"cle": "secondes", "nom": "Secondes", "type": "interrupteur", "defaut": false}
  ]
}
```

| Champ | Rôle |
|---|---|
| `id` | minuscules, chiffres et tirets, de 2 à 32 caractères, et pas le nom d'une extension du jeu |
| `reglages` | (facultatif, 16 au plus) ses réglages, sous la roue à côté de son interrupteur. `type` : `nombre` (avec `min`, `max`, `pas`, `unite`) ou `interrupteur`. Le programme les lit par `client.Setting(clé)` (un nombre) ou `client.Flag(clé)` (oui ou non). |
| `allumee` | (facultatif) `false` : éteinte tant que le joueur ne l'allume pas |
| `taille` | (facultatif) `false` : pas de réglage de taille (une extension qui ne dessine pas) |

`main.go` :

```go
package main

import (
	"strconv"

	"github.com/Louisdelez/epicube-craft/kit-go/client"
)

func main() {}

func init() {
	client.Start(func() {
		client.OnHUD(func() {
			hp, maxHP := client.Health()
			client.Text(4, 4, strconv.Itoa(int(hp))+" / "+strconv.Itoa(int(maxHP)), client.Red)
		})
		client.OnKey(func(key string) {
			if key == "KeyK" {
				client.Chat("Coucou !")
			}
		})
	})
}
```

Une extension utilise le kit du côté écran des mods, [`kit-go/client`](../kit-go/client). Les coordonnées sont en points d'interface (l'écran fait `client.Screen()` points).

| Événement | Reçoit |
|---|---|
| `OnHUD` | rien, à chaque image : on y dessine |
| `OnKey` | le nom de la touche enfoncée en jeu (`KeyK`, `Digit1`, `F7`...) |

Pour dessiner et agir :

| Fonction | Rôle |
|---|---|
| `Text(x, y, texte, couleur)`, `TextWidth(texte)` | écrit ; largeur d'un texte |
| `Rect(x, y, l, h, couleur)` | un rectangle |
| `Icon(x, y, taille, objet)`, `IconID(x, y, taille, numéro)` | l'icône d'un objet, par son mot (`diamant`) ou son numéro |
| `Quad(coins, couleurs)` | un quadrilatère quelconque, une couleur par coin (une flèche, une aiguille) |
| `Grid(x, y, l, h, colonnes, couleurs)` | une grille de cases colorées, en un seul dessin (une carte) |
| `Screen()` | la taille de l'écran |
| `Sound(son, volume)` | un bruitage du jeu |
| `Chat(texte)` | écrit dans son propre chat |
| `Log(texte)` | écrit dans le journal du jeu |

Pour lire ce que voit le joueur :

| Fonction | Rend |
|---|---|
| `PlayerPos()` | x, y, z |
| `Health()`, `Food()` | vie et vie maximale ; faim, de 0 à 20 |
| `Look()` | cap en degrés (0 nord, 90 est), inclinaison |
| `Held()`, `Offhand()`, `Armor(i)` | l'objet tenu, celui de la main gauche, la pièce d'armure `i` (1 tête, 2 torse, 3 jambes, 4 pieds) : `Name`, `Count`, `Wear` (usure restante), `MaxWear` (0 s'il ne s'use pas), `ID` ; faux si rien |
| `CountOf(numéro)` | combien le joueur en porte |
| `FPS()`, `Ping()` | images par seconde, latence en ms |
| `GameTime()` | l'heure du jeu, de 0 à 24 |
| `Dimension()`, `GameMode()` | le monde (0 surface, 1 Yomi, 2 Takamagahara), le mode de jeu |
| `Debug()` | l'écran de débogage (F3) est ouvert |
| `Map(x, z, l, p, plafond)` | les colonnes du monde vues du ciel (couleur, hauteur), 256 × 256 au plus ; `MapRaw` et `ParseMap` pour la garder d'une image à l'autre (`MapRaw` garde la dernière carte reçue : quand elle n'a pas changé, le jeu ne la renvoie pas) |
| `Cave()` | sous terre : la hauteur du plafond |
| `Nearby(rayon)` | les joueurs et les créatures autour (`"joueur"`, `"hostile"`, `"creature"`, x, z) |
| `Setting(clé)`, `Flag(clé)` | ses propres réglages |

Et pour s'accorder avec le jeu :

| Fonction | Rôle |
|---|---|
| `NightVision(lumière)` | éclaire le monde pour cette image (de 0 à 1) ; la touche de vision nocturne l'allume et l'éteint |
| `Reserve(zone, a, b)` | dit au jeu la place qu'elle prend, pour qu'il range le reste autour : `"haut"` (les barres de boss descendent), `"haut-gauche"`, `"droite"` (les effets se rangent à gauche), `"notifications"` (où commencent les notifications), `"bas-droite"` (les sous-titres s'écartent) |

## Écrire une extension en Rust

Pour une extension qui calcule beaucoup à chaque image. Partez du modèle [`modeles/extension-rust`](../modeles/extension-rust). C'est la même extension que le modèle Go (l'heure du jeu, la vie avec la touche K). Il faut [Rust](https://rustup.rs) et sa cible WebAssembly (`rustup target add wasm32-unknown-unknown`). `construire.sh` (ou `construire.bat`) fait `extension.wasm`. Le dossier garde le même `extension.json`.

```rust
use epicube_mod::client::extension::*;
use epicube_mod::client::*;

epicube_mod::start!(init);

fn init() {
    on_hud(|| {
        let (hp, max) = health();
        draw::text(4.0, 4.0, &format!("{} / {}", hp as u32, max as u32), [1.0, 0.3, 0.3, 1.0]);
    });
}
```

Le dessin est dans `epicube_mod::client` (`on_hud`, `on_key`, `chat`, `sound`, `draw::text`, `draw::rect`, `draw::icon`, `draw::icon_id`, `draw::quad`, `draw::grid`, `draw::screen`). Ce que voit le joueur est dans `epicube_mod::client::extension` (`fps`, `ping`, `game_time`, `health`, `food`, `look`, `player_pos`, `held`, `offhand`, `armor`, `count_of`, `map`, `map_raw`, `parse_map`, `cave`, `nearby`, `setting`, `flag`, `night_vision`, `reserve`). Ce sont les fonctions du tableau ci-dessus, aux mêmes noms écrits à la manière de Rust.

Un autre exemple : [`exemples/extensions/barre-de-vie`](../exemples/extensions/barre-de-vie). Pour l'essayer, construisez-le, copiez son dossier dans `extensions`, puis **Recharger**.

## Publier

La bibliothèque lit `GET /api/games/epicube-craft/extensions` sur Epicube Hub (même forme que la liste des mods : `slug`, `name`, `description`, `author`, `version`, `size_bytes`, `sha256`) et télécharge `/api/games/epicube-craft/extensions/<id>/download`. Tant que le Hub ne propose pas ces adresses, l'onglet le dit et le reste marche.

## Limites

- Une extension dessine et lit ; elle ne peut rien envoyer au serveur ni changer le monde.
- Les images (`client.Image`) des mods ne sont pas offertes aux extensions.
- Chaque événement a 10 ms ; une extension qui en prend plus est interrompue et son erreur écrite dans le journal. Comme un mod, elle tourne dans un bac à sable WebAssembly, sans accès aux fichiers, au réseau ni au système.
- Les extensions écrites en Lua avant le passage à Go ne sont plus lues : il faut les réécrire en Go.

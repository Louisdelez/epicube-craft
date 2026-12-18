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
| Images par seconde et ping | en haut, à gauche | les images par seconde et la latence avec le serveur (ms), en vert, jaune ou rouge ; cachées quand F3 est ouvert ; si on le veut, la latence de chaque joueur de la partie dessous | taille, ping, ping des autres joueurs | allumée |
| Vision nocturne | partout | on voit comme en plein jour, la nuit, sous terre, dans le Yomi ; la touche **N** (Contrôles → « Vision nocturne ») l'allume et l'éteint | intensité (25 à 100 %) | éteinte |
| Équipement | en bas, à droite | l'armure portée en colonne (tête en haut), puis l'objet tenu et celui de la main gauche ; pour ce qui s'use, les blocs ou les coups qui restent sur le total (`245/250`), du vert au rouge ; pour le reste, combien on en porte. Ou bien l'armure en ligne au-dessus de la barre rapide, une jauge d'usure sous chaque pièce | taille, objet tenu, au-dessus de la barre rapide | allumée |
| Visée | en haut, au milieu, sous la boussole | ce que l'on vise : un bloc avec son icône, son nom et l'outil qui le mine (en rouge si l'objet tenu est trop faible), le minage en cours ; une créature avec sa vie ; un joueur | taille, ignorer les plantes, outil à prendre, écart en haut | allumée |
| Effets détaillés | en haut, à droite | à la place des ofuda : chaque effet avec son nom, son niveau, le temps qui reste (il clignote les dix dernières secondes) et une barre qui se vide | taille, barres de durée, noms | éteinte |
| Objets ramassés | à droite, au-dessus de l'équipement | chaque objet ramassé quelques secondes : son icône, « + 3 Riz » et ce qu'on en porte en tout ; deux ramassages du même objet se cumulent | taille, durée, total porté | éteinte |
| Inventaire à l'écran | au-dessus de la barre rapide (ou en bas, à gauche) | les 27 cases du sac en petit, avec le nombre de chaque pile et l'usure des outils | taille, position, cases vides, fond | éteinte |
| Vie et armure au-delà de 20 | à la place des cœurs | la vie, l'absorption et l'armure sur une rangée de dix chacune : chaque tour de vingt points recouvre le précédent d'une autre couleur, « ×3 » et les points s'écrivent à gauche | taille, points en chiffres | éteinte |
| Monture | au-dessus de la faim | en selle : la vie de la monture au-dessus de la faim (qui reste visible), son nom et sa vitesse, la barre de saut debout contre la barre rapide (l'expérience reste visible) | taille, vitesse | éteinte |
| Indicateur de recharge | sous le viseur (ou à côté de la barre rapide) | l'indicateur d'attaque, plus l'arc qui se tend, l'aliment entamé, le bouclier abattu et le hoko qui se charge, avec l'icône de l'objet | taille, position | éteinte |
| Viseur dynamique | au milieu | un viseur qui change : un point dans le vide, une croix sur un bloc (grise s'il ne se récolte pas), des crochets sur une créature (rouges si elle est hostile, bleus sur un joueur) avec sa vie, des branches qui s'écartent quand l'arc n'est pas tendu | taille, point dans le vide, vie de la cible | éteinte |
| Noms des contrées | au milieu, en haut | en entrant dans une autre contrée, son nom en grand qui s'efface ; en changeant de monde, le nom du monde et la contrée dessous | taille, seulement les mondes, durée | éteinte |
| Écran d'informations | à la place de F3 | quand F3 est ouvert, des modules en couleur : performances, position, monde (contrée, lumière, heure), visée, joueur (vitesse, vie, armure, expérience) | taille, modules monde, visée, joueur | éteinte |
| Faim détaillée | à la place de la faim | les onigiris avec, en plus, la saturation (un liseré doré) et l'épuisement (un trait sous la barre) ; une nourriture en main fait clignoter ce qu'elle rendra ; son info-bulle dit la faim et la saturation rendues, et ses effets | taille, saturation, épuisement, aperçu, info-bulle | éteinte |
| Barre d'armure détaillée | à la place de l'armure | chaque point d'armure à la couleur de sa pièce (cuir, bambou, fer, mailles, or, diamant, tamahagane, akagane), les pièces enchantées qui scintillent, la robustesse au bout | taille, robustesse, scintillement | éteinte |
| Objet tenu | au-dessus du nom de l'objet tenu | quand l'objet en main change, ses enchantements s'écrivent au-dessus de son nom, puis s'effacent | taille, durée | éteinte |
| Objets nouveaux | dans l'inventaire, sur la barre rapide | une étoile sur ce qu'on porte pour la première fois de la partie, jusqu'à ce que la souris passe dessus | taille, barre rapide | éteinte |
| Usure en chiffres | sur les cases | l'usure qui reste, en chiffres ou en pourcentage, sur la barre rapide et dans les écrans du jeu, et en entier dans l'info-bulle | taille, pourcentage, barre rapide, écrans | éteinte |
| Enchantements expliqués | dans l'info-bulle | ce que fait chaque enchantement, et son niveau maximal | taille, niveau maximal | éteinte |
| Fiche d'outil | dans l'info-bulle | le temps que met l'outil à casser les blocs de son métier, s'il les récolte ; les dégâts par seconde d'une arme | taille, armes | éteinte |
| Comparer l'équipement | dans l'info-bulle | une armure ou une arme comparée à ce qu'on porte ou tient : armure, robustesse, recul, dégâts, vitesse, en vert ou en rouge | taille | éteinte |
| Contenu des boîtes | au survol | le contenu d'une bourse kinchaku ou d'un jūbako en icônes, sans l'ouvrir ; si on le veut, celui de la bourse tenue | taille, bourse tenue | éteinte |
| Recettes | sa fenêtre (**R**, et **U** sur un objet) | tous les objets du jeu, par onglet, avec une recherche ; les recettes d'un objet (artisanat, cuisson, alambic, tailleur de pierre, forge) et ses usages ; un clic sur un ingrédient suit sa recette, Retour arrière revient ; des favoris pour la partie | taille, recettes pas encore apprises | éteinte |
| Exploits | sa fenêtre (**J**) | tous les exploits de l'emaki, rouleau par rouleau, en arbre, avec une recherche ; leur description, où ils en sont, et ce qui manque encore | taille, exploits cachés | éteinte |
| Statistiques | sa fenêtre (**K**) | le carnet : les statistiques générales, puis objet par objet et créature par créature, triables par colonne, avec une recherche | taille | éteinte |

Toute extension a le réglage de taille (sauf si son `extension.json` dit `"taille": false`) : elle dessine à cette échelle, et `client.Screen()` donne la taille de l'écran en conséquence.

Les extensions du jeu sont elles-mêmes écrites en Go, dans [`extensions-du-jeu`](../extensions-du-jeu) : de bons exemples, de la boussole (une cinquantaine de lignes) à la mini-carte.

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
| `OnTick` | rien, vingt fois par seconde (le rythme du jeu) : pour compter le temps |
| `OnPickup` | un objet ramassé : `Word`, `Name`, `Count`, `ID` |
| `OnHurt` | la vie perdue et la vie qui reste |
| `OnHit` | ce que le joueur frappe, comme `Target` |
| `OnDeath` | le message de la mort |
| `OnExploit` | la clé et le titre d'un exploit réussi |
| `OnBiome` | le nom de la contrée où l'on entre, et le monde ; aussi à l'arrivée et en changeant de monde |
| `OnScreen` | la fenêtre qui s'ouvre (`chest`, `crafting`, `chat`...) ; vide quand elle se ferme |
| `OnTotem` | rien : un omamori d'immortalité vient de sauver le joueur |
| `OnBite` | rien : un poisson mord à sa ligne |
| `OnTooltip` | la case dont le jeu écrit l'info-bulle (`"slot:4"`, `"cont:12"`...) : `Tip(ligne)` y ajoute des lignes |
| `OnWindowDraw` | rien : un écran du jeu est ouvert et vient d'être dessiné ; ce qu'on dessine ici paraît par-dessus |
| `OnClick`, `OnRelease` | dans sa propre fenêtre : x, y et le bouton (0 gauche, 1 droit) |
| `OnWheel` | dans sa propre fenêtre : la molette (positif vers le haut) |
| `OnText` | dans sa propre fenêtre : le texte tapé |
| `OnClose` | sa fenêtre se ferme (Échap) |

Pour dessiner et agir :

| Fonction | Rôle |
|---|---|
| `Text(x, y, texte, couleur)`, `TextWidth(texte)` | écrit ; largeur d'un texte |
| `TextSize(x, y, taille, texte, couleur)` | écrit plus grand ou plus petit (1 la taille ordinaire, de 0,5 à 4) ; sa largeur est `TextWidth(texte) × taille` |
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
| `XP()` | niveau d'expérience, avancée vers le suivant (0 à 1) |
| `Air()` | l'air sous l'eau en bulles, et le plein (10) |
| `ArmorPoints()`, `Absorption()` | points d'armure et robustesse ; vie dorée |
| `Effects()` | les effets : `Name`, `Level` (1 pour I), `Seconds` (-1 sans fin), `Color` (0xRRGGBB), `Good` |
| `Cooldown()` | le retour en garde de l'arme tenue (0 juste après un coup, 1 prête) |
| `Using()` | ce que le joueur utilise (`"arc"`, `"manger"`, `"hoko"`, `"bouclier"`, `"bouclier-abattu"`, `"longue-vue"`) et où il en est (0 à 1) ; faux s'il n'utilise rien |
| `Slot(i)`, `Selected()` | la case `i` de l'inventaire (0 à 8 la barre rapide, 9 à 35 le sac), comme `Held` ; la case tenue |
| `Motion()` | la vitesse en blocs par seconde (x, y, z) |
| `State()` | ce que fait le joueur : `OnGround`, `Sneaking`, `Sprinting`, `Gliding`, `Underwater`, `Burning`, `Sleeping`, `Flying`, `Riding` |
| `Mount()` | la monture : `Word`, `Name`, `HP` et `MaxHP` (-1 pour un véhicule), `Jump` (la barre de saut, -1 si elle ne saute pas) ; faux à pied |
| `Biome()`, `BiomeAt(x, z)` | le nom de la contrée |
| `Light()`, `LightAt(x, y, z)` | la lumière des blocs et celle du ciel (0 à 15) ; faux hors du monde chargé |
| `Players()` | les joueurs de la partie : `Name`, `Ping`, `Mode`, `Platform` |
| `Target()` | ce que l'on vise : `Kind` (`"bloc"`, `"hostile"`, `"creature"`, `"joueur"`), `ID`, `Word`, `Name`, `X`, `Y`, `Z`, `HP` et `MaxHP` d'une créature ; pour un bloc, `Face`, `Progress` (le minage), `Tool` (l'outil qui le mine vite) et `Harvest` (l'objet tenu le récolte) ; faux si l'on ne vise rien |
| `Entities(rayon)` | les joueurs, les créatures et les objets au sol autour (128 blocs au plus) : `Kind` (`"objet"` en plus), `ID`, `Word`, `Name`, `X`, `Y`, `Z`, `HP`, `MaxHP`, `Age` (l'âge d'un objet au sol) |
| `Block(x, y, z)` | le bloc à cette case : `Word`, `Name`, `Meta` ; faux si cette partie du monde n'est pas chargée |
| `SheetAt(case)`, `SheetOf(numéro, variante)` | la fiche d'un objet : `Word`, `Name`, `Count`, `MaxStack`, `Durability`, `MaxDurability`, `Rarity`, `ID`, `Potion` ; `Food` (-1 : ne se mange pas), `Saturation`, `FoodEffects` ; `Tool`, `Tier`, `HarvestLevel` ; `Damage`, `AttackSpeed` ; `ArmorPiece`, `Armor`, `Toughness`, `KnockbackResistance` ; `Enchants` (`Name`, `Level`, `MaxLevel`, `Desc`, `Curse`) ; `Contents` (une bourse, un jūbako). La case : `"main"`, `"main-gauche"`, `"curseur"`, `"survol"`, `"slot:0"` à `"slot:35"`, `"armure:1"` à `"armure:4"`, `"cont:i"`, `"grille:i"`, `"resultat"` |
| `Dig(case, bloc)` | le temps pour casser un bloc (par son mot) avec l'objet d'une case, si c'est le bon outil, si le bloc tombe |
| `Satiety()` | la saturation et l'épuisement (de 0 à 4) |
| `Window()`, `Hover()`, `Slots()` | l'écran du jeu ouvert (`"inventory"`, `"chest"`... vide : aucun) et la taille de son contenu ; la case sous la souris, sa position et sa taille ; toutes ses cases |
| `RecipesFor(case)`, `UsesOf(case)` | les recettes qui donnent l'objet d'une case, ou qui s'en servent : `Kind` (`"artisanat"`, `"cuisson"`, `"alambic"`, `"tailleur"`, `"forge"`), `W`, `H`, `Cells`, `Out`, `Known` (dans le recueil du joueur) ; `RecipesForID` et `UsesOfID` par numéro |
| `Items(onglet)`, `Tabs()` | les objets du jeu dans l'ordre de l'inventaire créatif (un onglet, ou tous avec -1) ; les noms des onglets |
| `Trades()` | le marchand ouvert : titre, niveau, offres (`Cost`, `Cost2`, `Out`, `SoldOut`) |
| `Ask(quoi)`, `Exploits()`, `Missing(clé)`, `GetStats()` | `Ask("exploits")` ou `Ask("statistiques")` demande l'emaki ou le carnet au serveur (une fois par seconde au plus) ; ils se lisent quelques images plus tard : les exploits (`Key`, `Tab`, `Parent`, `Icon`, `Title`, `Desc`, `Frame`, `Hidden`, `Done`, `Have`, `Need`), ce qui manque à l'un d'eux, le carnet (`General`, `Items`, `Mobs`) |
| `Mouse()`, `Buttons()` | la souris, en points ; les boutons gauche et droit enfoncés |

Et pour s'accorder avec le jeu :

| Fonction | Rôle |
|---|---|
| `NightVision(lumière)` | éclaire le monde pour cette image (de 0 à 1) ; la touche de vision nocturne l'allume et l'éteint |
| `Reserve(zone, a, b)` | dit au jeu la place qu'elle prend, pour qu'il range le reste autour : `"haut"` (les barres de boss descendent), `"haut-gauche"`, `"droite"` (les effets se rangent à gauche), `"notifications"` (où commencent les notifications), `"bas-droite"` (les sous-titres s'écartent) |
| `Taken()` | la place que prennent déjà les extensions passées avant elle à cette image (`Top`, `TopLeft`, `Right`, `Toasts`, `CornerH`, `CornerW`) : les extensions du jeu passent les premières, celles qu'on ajoute peuvent se ranger autour |
| `OpenScreen()`, `CloseScreen()` | ouvre sa propre fenêtre : la souris se libère, les touches, les clics, la molette et le texte ne vont plus qu'à elle (pas au jeu ni à l'écran du jeu dessous) ; Échap la ferme. Elle se dessine dans `OnHUD`, par-dessus l'écran du jeu ouvert |
| `Above()` | dans `OnHUD` : ce qui se dessine ensuite, à cette image, passe par-dessus le HUD du jeu (la barre rapide, la vie, la faim), sous le chat. Sans lui, une extension dessine sous le HUD du jeu |
| `Hide(élément)` | masque pour cette image un élément du HUD du jeu, que l'extension dessine à sa façon : `"viseur"`, `"vie"`, `"faim"`, `"armure"`, `"air"`, `"effets"`, `"monture"`, `"experience"`, `"f3"`, `"joueurs"`, `"indicateur"` (le retour en garde), `"nom-objet"`. À appeler dans `OnHUD`, à chaque image |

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

Le dessin est dans `epicube_mod::client` (`on_hud`, `on_key`, `chat`, `sound`, `draw::text`, `draw::text_size`, `draw::rect`, `draw::icon`, `draw::icon_id`, `draw::quad`, `draw::grid`, `draw::screen`). Ce que voit le joueur est dans `epicube_mod::client::extension` (`fps`, `ping`, `game_time`, `health`, `food`, `look`, `player_pos`, `held`, `offhand`, `armor`, `count_of`, `map`, `map_raw`, `parse_map`, `cave`, `nearby`, `setting`, `flag`, `night_vision`, `reserve`, `taken`, `hide`, `xp`, `air`, `armor_points`, `absorption`, `effects`, `cooldown`, `using`, `slot`, `selected`, `motion`, `state`, `mount`, `biome`, `biome_at`, `light`, `light_at`, `players`, `target`, `entities`, `block`, `above`, `sheet_at`, `sheet_of`, `dig`, `satiety`, `hover`, `slots`, `window`, `tip`, `buttons`, `recipes_at`, `recipes_of`, `items`, `tabs`, `trades`, `exploits`, `missing`, `ask`, `stats`, et les événements `on_tick`, `on_pickup`, `on_hurt`, `on_hit`, `on_death`, `on_exploit`, `on_biome`, `on_screen`, `on_totem`, `on_bite`, `on_tooltip`, `on_window_draw`, `on_release`, `on_wheel` ; la fenêtre par `screen::open` et `screen::close`). Ce sont les fonctions du tableau ci-dessus, aux mêmes noms écrits à la manière de Rust.

Un autre exemple : [`exemples/extensions/barre-de-vie`](../exemples/extensions/barre-de-vie). Pour l'essayer, construisez-le, copiez son dossier dans `extensions`, puis **Recharger**.

## Publier

La bibliothèque lit `GET /api/games/epicube-craft/extensions` sur Epicube Hub (même forme que la liste des mods : `slug`, `name`, `description`, `author`, `version`, `size_bytes`, `sha256`) et télécharge `/api/games/epicube-craft/extensions/<id>/download`. Tant que le Hub ne propose pas ces adresses, l'onglet le dit et le reste marche.

## Limites

- Une extension dessine et lit ; elle ne peut rien envoyer au serveur ni changer le monde.
- La saturation et l'épuisement se lisent (`Satiety`) : le serveur les envoie au joueur au dixième près, quatre fois par seconde au plus quand ils changent (protocole 56). La vie des créatures aussi : le serveur la dit à ceux qui sont autour (protocole 55).
- Une extension ne garde rien d'une partie à l'autre : les favoris de *Recettes* durent le temps de la partie. Ses touches sont fixes (R, U, J, K) : elles ne se changent pas encore dans les Contrôles.
- Les images (`client.Image`) des mods ne sont pas offertes aux extensions.
- Chaque événement a 10 ms de calcul. Le temps compté est celui que l'extension calcule vraiment (le temps de son fil, pas l'horloge murale) : une image lente ou un ordinateur chargé ne lui est pas compté, ni le temps que le jeu met à répondre à ses fonctions. Restée sous ses 10 ms, elle met de côté le huitième de ce qu'elle n'a pas pris, jusqu'à 40 ms, où elle puise pour un événement plus long de temps en temps (un ramasse-miettes, une carte à relire) : 50 ms au plus. Toujours trop lente, elle épuise sa réserve ; une extension qui dépasse alors est interrompue et son erreur écrite dans le journal. Comme un mod, elle tourne dans un bac à sable WebAssembly, sans accès aux fichiers, au réseau ni au système.
- Les extensions écrites en Lua avant le passage à Go ne sont plus lues : il faut les réécrire en Go.

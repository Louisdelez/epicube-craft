# Mods

Un mod change le jeu lui-même. Il peut ajouter des blocs, des objets, des outils, de la nourriture, des recettes, des minerais semés dans le monde, des créatures, des commandes, des règles, des fenêtres et des sons. Un mod peut aussi être un mode de jeu entier. C'est l'équivalent des mods NeoForge et Fabric de Minecraft, des petits comme des très gros.

Un mod a **deux côtés** : le côté serveur agit sur le monde, le côté écran dessine chez chaque joueur. Les deux s'écrivent dans le même programme.

- **Sur un serveur**, les mods sont ceux du serveur. Le joueur qui le rejoint les reçoit automatiquement, par la connexion du jeu, avant d'entrer. Il n'a rien à installer.
- **En solo**, les mods sont ceux que le joueur a installés depuis **Paramètres → Mods**.

Ce qui ne concerne que l'administration d'un serveur est un [plugin](plugins.md). Ce qui ne change que l'écran d'un joueur est une [extension](extensions.md). La vue d'ensemble est dans [Modifier le jeu](modifier-le-jeu.md).

## Installer des mods

| Où | Comment |
|---|---|
| Dans le jeu | **Paramètres → Mods** : la bibliothèque d'Epicube Hub. *Installer*, *Mettre à jour*, *Supprimer*. |
| À la main | Déposer l'archive `.zip` du mod (ou son dossier) dans le dossier `mods`, à côté du jeu. |
| Sur un serveur dédié | Déposer les mods dans le dossier `mods`, à côté de `epicube-craft-server`, puis redémarrer le serveur. |

Les mods reçus d'un serveur sont gardés dans `mods/cache`. Ils ne sont pas retéléchargés la fois suivante, et ne s'appliquent pas au solo.

## Go ou Rust

| | Go | Rust |
|---|---|---|
| Pour | presque tout : du petit mod de trois commandes au mode de jeu complet | les cas très exigeants : beaucoup de calcul à chaque tick, de grosses données |
| Programme | `mod.wasm`, un seul fichier pour les deux côtés | `serveur.wasm` et `client.wasm`, un par côté |
| Taille | environ 2 Mo | quelques dizaines de Ko |
| Apprendre | facile | exigeant |

Les deux ont exactement les mêmes possibilités. Pour un joueur, il n'y a aucune différence : un mod est un mod.

## Contenu d'un mod

```text
mon-mod/
  mod.json        identité du mod
  mod.wasm        le programme en Go (ou serveur.wasm et client.wasm en Rust)
  config.json     (facultatif) réglages de l'administrateur du serveur
  textures/       images PNG : blocs, objets, images de ses fenêtres
  sons/           bruitages (ogg, wav, mp3, flac)
  musiques/       morceaux : jour_1.ogg, yomi_1.ogg, sakura_1.ogg... (le lieu, puis un numéro)
  modeles/        modèles Blockbench de ses créatures
  noms/           en.json et ja.json : ses noms en anglais et en japonais, {"rubis": "Ruby"}
  main.go         les sources : elles ne sont pas envoyées aux joueurs
```

Le serveur lit `serveur.wasm` s'il existe, sinon `mod.wasm`. Le joueur lit `client.wasm` s'il existe, sinon `mod.wasm`.

`mod.json` :

```json
{
  "id": "mon-mod",
  "name": "Mon mod",
  "version": "1.0.0",
  "description": "Ce que fait le mod, en une phrase.",
  "author": "Moi",
  "depends": { "rubis": ">=1.2" },
  "reglages": [
    { "cle": "recompense", "nom": "Ambre par minerai", "type": "nombre", "defaut": 0, "min": 0, "max": 5, "pas": 1 }
  ]
}
```

| Champ | Rôle |
|---|---|
| `id` | minuscules, chiffres et tirets, de 2 à 32 caractères |
| `depends` | (facultatif) les mods dont il a besoin, avec leur version minimale (`"*"` : n'importe laquelle). Ils sont chargés avant lui. S'il en manque un, il n'est pas chargé et le journal dit pourquoi. S'écrit aussi `["rubis"]`. |
| `reglages` | (facultatif) ce que l'hôte règle avant d'ouvrir la partie (la roue dentée de l'écran **Jouer**). Le programme les lit par `server.SettingNum`, `SettingBool` ou `SettingText`. `type` : `nombre` ou `interrupteur`. |
| `mode` | (facultatif) fait du mod un mode de jeu, voir plus bas |

Un mod pèse 1 Go au plus, et il n'y a pas de limite au nombre de ses fichiers.

## Un mod en Go

Partez du modèle [`modeles/mod-go`](../modeles/mod-go) : copiez le dossier, changez l'`id` de `mod.json`, modifiez `main.go`, puis lancez `construire.sh` (ou `construire.bat`). Il faut [Go](https://go.dev/dl/) 1.24 ou plus.

```go
package main

import (
	"strconv"

	"github.com/Louisdelez/epicube-craft/kit-go/client"
	"github.com/Louisdelez/epicube-craft/kit-go/server"
)

func main() {}

func init() {
	server.Start(func() {
		rubis := server.RegisterBlock(server.Block{ID: "rubis", Name: "Bloc de rubis", Hardness: 3, Light: 9, Tool: "pioche"})

		server.OnJoin(func(p server.Player) {
			p.Tell("Bienvenue " + p.Name + " !")
		})

		server.Command("rubis", "Donne des blocs de rubis", func(p server.Player, args string) string {
			n, err := strconv.Atoi(args)
			if err != nil {
				n = 8
			}
			p.Give(rubis, n)
			p.Send("rubis", strconv.Itoa(n)) // vers le côté écran de ce joueur
			return "Voilà."
		})

		server.OnBreak(func(p server.Player, x, y, z int, block string) bool {
			return block != "pierre" // faux : le bloc reste en place
		})
	})

	client.Start(func() {
		recus := "0"
		client.OnMessage(func(name, data string) { recus = data })
		client.OnHUD(func() { client.Text(4, 40, "Rubis reçus : "+recus, client.White) })
	})
}
```

Un mod n'a pas de `main` : tout se déclare dans `server.Start` et `client.Start`. Un programme qui n'a qu'un côté n'appelle que l'un des deux. Les fonctions du kit sont décrites dans le code ([`kit-go/server`](../kit-go/server), [`kit-go/client`](../kit-go/client)). Les éditeurs les montrent à la frappe.

### Côté serveur (`kit-go/server`)

Les événements. Une fonction qui rend `false` refuse l'action. On peut en déclarer plusieurs pour un même événement.

| Fonction | Reçoit | Rendre `false` |
|---|---|---|
| `OnJoin`, `OnLeave` | le joueur | |
| `OnChat` | le joueur, le texte | le message n'est pas diffusé |
| `OnBreak` | le joueur, x, y, z, le bloc | le bloc reste en place |
| `OnPlace` | le joueur, x, y, z, le bloc | le bloc n'est pas posé |
| `OnInteract` | le joueur, x, y, z, le bloc (clic droit sur un bloc) | le jeu n'en fait rien |
| `OnUse` | le joueur, l'objet tenu (clic droit) | le jeu n'en fait rien |
| `OnHit` | le joueur qui frappe, le pseudo de celui qu'il frappe | le coup n'est pas porté |
| `OnDeath` | le joueur, le pseudo de celui qui l'a tué (ou vide) | |
| `OnRespawn` | le joueur | |
| `OnMobDeath` | la créature, x, y, z | |
| `OnMessage` | le joueur, un nom, un texte (envoyés par son côté écran) | |
| `OnTick` | rien, 20 fois par seconde | |
| `OnEvent(nom, f)` | le texte et l'identifiant de l'émetteur, quand un mod ou un plugin appelle `Emit(nom, texte)` | |

Le reste :

| Fonction | Rôle |
|---|---|
| `Command(nom, aide, f)` | ajoute `/nom` ; `f` reçoit le joueur et le reste de la ligne, et ce qu'elle rend lui est affiché. Pas de tiret dans le nom, ni le nom d'une commande du jeu. |
| `RegisterBlock(Block{...})` | ajoute un bloc ; rend son nom complet, `mod:bloc` |
| `RegisterItem(Item{...})` | ajoute un objet ; rend son nom complet, `mod:objet` |
| `Shaped(sortie, nombre, motif, clé)`, `Smelt(entrée, sortie)` | le motif d'un objet, dont le jeu tire un schéma à bâtir cube par cube ; une cuisson au four |
| `AddOre(Ore{...})` | sème un minerai dans la roche du monde |
| `RegisterMob(Mob{...})` | ajoute une créature ; rend son nom complet, `mod:creature` |
| `Say(texte)`, `Announce(texte)` | écrit dans le chat de tous ; affiche un message au centre de l'écran de tous |
| `SetRule(règle, oui)` | `"pvp"` (combat entre joueurs), `"regen"` (la vie remonte seule), `"mobs"` (les créatures naissent d'elles-mêmes) |
| `Players()`, `Find(pseudo)` | les joueurs connectés ; un joueur par son pseudo |
| `BlockAt(x, y, z)`, `SetBlock(x, y, z, bloc)` | lit et pose un bloc |
| `Fill(x1, y1, z1, x2, y2, z2, bloc)` | remplit un pavé (200 000 blocs au plus) |
| `Top(x, z)` | hauteur du bloc plein le plus haut de la colonne ; sous l'eau, celle du fond |
| `Time()`, `SetTime(heure)` | heure du jour, de 0 à 24 |
| `Spawn(créature, x, y, z)` | fait naître une créature du jeu (`cerf`, `oni`...) ou d'un mod |
| `DropItem(objet, nombre, x, y, z)`, `Explode(x, y, z, puissance)` | laisse tomber des objets ; une explosion |
| `SoundAt(son, x, y, z, volume)` | un bruitage entendu autour d'un endroit |
| `Chest(x, y, z, objet, nombre)` | range des objets dans le coffre posé là (il est posé s'il n'y en a pas) |
| `Island(x, y, z, rayon, bloc)` | une île flottante en forme de coupe |
| `StoreGet(clé)`, `StoreSet(clé, valeur)`, `StoreDelete(clé)` | la mémoire du mod, enregistrée avec le monde |
| `SettingNum`, `SettingBool`, `SettingText` | les réglages de l'hôte (`reglages` de `mod.json`) |
| `ConfigText`, `ConfigNum`, `ConfigBool`, `ConfigList`, `ConfigJSON`, `ConfigKeys` | les réglages de l'administrateur (`config.json`, voir [Plugins](plugins.md#réglages-de-ladministrateur)) |
| `Emit(nom, texte)` | prévient les autres mods et plugins (`OnEvent`) |
| `Loaded(id)`, `LoadedAll()` | un autre mod est-il chargé, et en quelle version |
| `Log(texte)` | écrit dans le journal du serveur |

Un joueur (`server.Player`) : `p.Name`, `p.ID`, `Tell(texte)`, `Info(texte)` (au centre de son écran), `Give(objet, nombre)`, `GiveEnchanted(objet, enchantement, niveau)`, `Pos()`, `Teleport(x, y, z)`, `Health()`, `SetHealth(vie)`, `Hunger()`, `SetHunger(faim)`, `Mode()`, `SetMode(mode)`, `Kick(raison)`, `Send(nom, texte)` (vers son côté écran), `Online()`, `Count(objet)`, `Take(objet, nombre)`, `Held()`, `Dimension()`, `Sound(son, volume)`, `Damage(points)`, `SetHome(x, y, z)` (où il revient après sa mort), `Clear()` (vide son inventaire), `Enchant(enchantement, niveau)` (l'objet qu'il tient), `TakeHeld()` et `GiveStack(jeton)` (prend la pile qu'il tient, entière, usure et enchantements compris, puis la rend : de quoi faire un coffre, une boutique, un hôtel des ventes), `IsOp()`.

Le monde se charge de lui-même là où un programme lit ou écrit : un mod peut bâtir une arène loin de tout joueur.

Un bloc ou un objet se désigne par son mot dans la commande `/donner` (`pierre`, `planches`, `diamant`, `baton`...), ou par `mod:nom` pour ce qu'un mod ajoute (le nom seul suffit à l'intérieur du même mod). `air` retire un bloc ; l'eau et la lave s'appellent `eau` et `lave`. L'eau suit ses vraies lois : un trou creusé plus bas qu'un lac ou que la mer, et qui les touche, se remplit. Un son se désigne par son nom dans le dossier `audio/sfx` du jeu, ou par `mod:fichier` pour un son du dossier `sons` d'un mod.

Un bloc (`server.Block`) :

| Champ | Rôle | Par défaut |
|---|---|---|
| `ID` | identifiant | obligatoire |
| `Name` | nom affiché | l'identifiant |
| `Texture` | image du dossier `textures` ; ou `Top`, `Side`, `Bottom`, une par face | `<id>.png` |
| `Hardness` | dureté : 1 terre, 2 bois, 3 minerai ; négative = incassable | 1 |
| `Light` | lumière émise, de 0 à 15 | 0 |
| `Tool` | `"pioche"`, `"hache"` ou `"pelle"` | aucun |
| `Transparent` | laisse passer la lumière | non |
| `Drop`, `NoDrop` | objet laissé quand on le casse ; rien du tout | le bloc |
| `Plant` | deux plans croisés, que l'on traverse | un cube |

Un objet (`server.Item`) :

| Champ | Rôle | Par défaut |
|---|---|---|
| `ID`, `Name`, `Texture` | comme pour un bloc | |
| `Stack` | taille d'une pile | 64 |
| `Food`, `Saturation` | un aliment : faim rendue, réserve | ne se mange pas |
| `Fuel` | un combustible : secondes de feu | 0 |
| `Tool`, `Tier`, `Durability` | un outil : `"pioche"`, `"hache"`, `"pelle"`, `"epee"`, `"houe"` ; niveau de 0 (bois) à 4 ; nombre d'usages | pas un outil |
| `Damage` | dégâts d'une arme | ceux de l'outil |

Recettes, cuisson et minerai :

```go
server.Shaped("pioche", 1, []string{"GGG", " B ", " B "}, map[rune]string{'G': gemme, 'B': "baton"})
server.Smelt(minerai, gemme)
server.AddOre(server.Ore{Block: minerai, Veins: 5, Size: 6, MinY: 4, MaxY: 90}) // Dimension 1 : Yomi, 2 : Takamagahara ; ou World: "mon-monde"
```

Une créature reprend le comportement et la silhouette d'une créature du jeu, avec ses propres caractéristiques :

```go
server.RegisterMob(server.Mob{ID: "golem", Name: "Golem de rubis", Base: "oni",
	Health: 60, Damage: 7, Scale: 1.4, Color: [3]float64{1, 0.45, 0.5},
	Rarity: 0.05,           // un oni sur vingt naît golem
	Model:  "golem.bbmodel", // facultatif : son propre modèle
	Loot:   []server.Loot{{Item: gemme, Min: 2, Max: 5}}})
```

`Model` est un fichier [Blockbench](https://www.blockbench.net) du dossier `modeles` du mod, avec sa texture incorporée (256 × 256 pixels au plus ; elle se charge quand on voit la créature). Le plus simple est de partir d'un modèle du jeu : **Paramètres → Exporter les ressources** les écrit dans `assets/models`. Sans `Model`, la créature garde la silhouette de sa base.

`Base` : `cerf`, `sanglier`, `tanuki`, `grue`, `oni`, `squelette`, `araignee`, `lanterne`, `yurei` ou `wanyudo`.

Les textures sont des PNG carrés (16, 32 ou 64 pixels de côté). Il n'y a pas de limite au nombre de blocs, d'objets, de créatures, de recettes, de textures ni de mondes : une texture ou un modèle ne se charge que lorsqu'on le voit. Les numéros donnés aux blocs, aux objets et aux mondes sont retenus avec la partie (fichier `registre` du monde) : un bloc posé garde son sens d'une partie à l'autre.

Un mod peut aussi ajouter ses mondes. On y va et on en revient avec tout ce que l'on porte :

```go
server.RegisterWorld(server.World{ID: "plaine", Name: "La plaine",
	Layers: []server.Layer{{Block: "socle"}, {Block: "terre", Thickness: 20}, {Block: "herbe"}}})
server.RegisterWorld(server.World{ID: "jumeau", Name: "L'autre Japon"}) // sans couches : le relief du jeu, sur une autre graine
server.RegisterCommand("plaine", "va dans la plaine", func(p server.Player, _ string) string {
	p.Travel("plaine") // p.TravelTo("plaine", x, y, z) : à un endroit précis ; p.Travel("surface") : le retour
	return ""
})
```

`Travel` pose le joueur sur la terre ferme la plus proche. `NoDay`, `NoWeather`, `NoBeds`, `Hot` (l'eau s'évapore), `Ceiling` et `Scale` (comme Yomi : 8) règlent le reste. Un monde ne s'ouvre que lorsqu'un joueur y entre, et se referme quand il est vide : on peut en déclarer mille.

### Côté écran (`kit-go/client`)

| Fonction | Reçoit |
|---|---|
| `OnMessage` | un nom, un texte (envoyés par `Player.Send` côté serveur) |
| `OnHUD` | rien, à chaque image : c'est là qu'on dessine |
| `OnKey` | la touche enfoncée (`KeyG`, `F6`...) |
| `OnClick` | x, y, bouton (0 gauche, 1 droit), quand la fenêtre du mod est ouverte |
| `OnText` | le texte tapé, quand la fenêtre du mod est ouverte |
| `OnClose` | rien : la fenêtre vient d'être fermée par `Échap` |

| Fonction | Rôle |
|---|---|
| `Send(nom, texte)` | envoie un message au côté serveur (`OnMessage`) |
| `Chat(texte)` | écrit une ligne dans le chat du joueur |
| `Pos()` | position du joueur |
| `Text(x, y, texte, couleur)`, `TextWidth(texte)` | écrit à l'écran ; largeur d'un texte |
| `Rect(x, y, largeur, hauteur, couleur)` | un rectangle |
| `Image(x, y, largeur, hauteur, fichier, couleur)` | une image du dossier `textures` |
| `Icon(x, y, taille, objet)` | l'icône d'un objet ou d'un bloc |
| `Quad(coins, couleurs)`, `Grid(x, y, l, h, colonnes, couleurs)` | un quadrilatère quelconque ; une grille de cases colorées (une carte, un graphique) |
| `Screen()` | taille de l'écran |
| `OpenScreen()`, `CloseScreen()`, `Mouse()` | ouvre une fenêtre (la souris est libérée, le jeu ne reçoit plus les gestes) ; la ferme ; position de la souris |
| `Sound(son, volume)` | joue un bruitage |

Les mesures sont en points d'interface (l'écran en compte environ 640 × 360). Les couleurs : `client.RGBA(r, v, b, a)` de 0 à 1, ou `client.White`, `Black`, `Shadow`, `Gold`, `Red`, `Green` ; `.Alpha(a)` change la transparence.

## Un mod en Rust

Partez du modèle [`modeles/mod-rust`](../modeles/mod-rust). Il a deux crates, `serveur/` et `client/`, qui donnent `serveur.wasm` et `client.wasm`. Il faut Rust et sa cible WebAssembly :

```bash
rustup target add wasm32-unknown-unknown
```

`serveur/Cargo.toml` :

```toml
[lib]
crate-type = ["cdylib"]

[dependencies]
epicube-mod = { git = "https://github.com/Louisdelez/epicube-craft" }
```

`serveur/src/lib.rs` :

```rust
use epicube_mod::server::*;

epicube_mod::start!(init);

fn init() {
    let rubis = blocks::register(
        Block::new("rubis").name("Bloc de rubis").texture("rubis.png").hardness(3.0).light(9).tool(Tool::Pick),
    );
    on_join(|p| p.tell("Ce serveur a le mod Rubis : tapez /rubis."));
    command("rubis", "Donne des blocs de rubis", move |p, args| {
        p.give(&rubis, args.trim().parse().unwrap_or(8));
        Some("Voilà.".into())
    });
}
```

`construire.sh` compile les deux crates et range `serveur.wasm` et `client.wasm` dans le dossier du mod.

Les fonctions sont celles du kit Go, écrites à la manière de Rust : `on_join`, `on_break`, `on_use`, `on_mob_death`..., `command`, `emit`, `on_event`, `loaded`, `config::*` (`text`, `num`, `bool`, `list`, `json`), `blocks::register(Block::new(...))`, `items::register(Item::new(...))`, `recipes::shaped`, `recipes::smelt`, `worldgen::ore(Ore::new(...))`, `mobs::register(Mob::new(...))`, `world::*`, `store::*`, et les méthodes de `Player`. Côté écran : `on_hud`, `on_key`, `on_click`, `on_message`, `send`, `sound`, `screen::open`, `draw::text`, `draw::rect`, `draw::image`, `draw::icon`. La documentation du kit (`cargo doc -p epicube-mod --open`) les décrit toutes.

Un gros exemple, qui utilise tout : [`exemples/mods/rubis`](../exemples/mods/rubis). On y trouve un minerai semé dans le monde, une gemme, une pioche, une lame, une tarte, des recettes, une cuisson, une fleur et un golem. Il a aussi un compteur à l'écran et une boutique en jeu (touche `G`) avec images, icônes et son.

## Modes de jeu

Un mode de jeu (UHC, Bed Wars...) est un mod dont le `mod.json` porte une rubrique `mode`. Il apparaît alors à l'écran **Héberger une partie**, et les parties de ce mode forment une catégorie de l'écran **Multijoueur**.

```json
{
  "id": "uhc", "name": "UHC", "version": "1.0.0",
  "mode": {
    "name": "UHC",
    "about": "La vie ne remonte pas toute seule, la zone rétrécit, le dernier en vie gagne.",
    "tags": ["pvp", "survie"],
    "players": 16,
    "game": "aventure",
    "keep_world": false
  }
}
```

| Champ | Rôle |
|---|---|
| `name`, `about` | nom et phrase de présentation |
| `tags` | étiquettes des parties de ce mode dans la liste |
| `players` | nombre de places proposé |
| `game` | mode donné aux joueurs qui arrivent : `survie`, `creatif`, `aventure` ou `spectateur` |
| `keep_world` | `true` : le monde est gardé d'une partie à l'autre ; sinon chaque partie commence dans un monde neuf |

### La base d'un mini-jeu (`kit-go/minijeu`)

`minijeu.New(minijeu.Def{...})` s'occupe de l'attente des joueurs, du compte à rebours, des équipes et de qui est encore en jeu. Il gère aussi l'état affiché à l'écran, la commande `/<id> demarrer` et la victoire. Le jeu n'écrit que ce qui lui est propre :

```go
minijeu.New(minijeu.Def{
	ID: "pitchout", Name: "PitchOut", Min: 2,
	Void:  14,                       // tomber de 14 blocs sous l'arène tue
	Teams: []string{"Rouge", "Bleue"}, // facultatif : sans équipes, chacun pour soi
	Build: func(g *minijeu.Game) {
		server.Fill(g.OX-9, g.OY, g.OZ-9, g.OX+9, g.OY, g.OZ+9, "pierre")
	},
	Spawn: func(g *minijeu.Game, p server.Player, i, team int) {
		x, z := g.Ring(i, 6)
		p.Teleport(float64(x)+0.5, float64(g.OY)+1.2, float64(z)+0.5)
	},
	Death:  func(g *minijeu.Game, p server.Player, killer string) bool { return false }, // vrai : il reviendra
	Status: func(g *minijeu.Game, p server.Player) string { return strconv.Itoa(g.Count) + " en jeu" },
})
```

`g` donne `g.OX, g.OY, g.OZ` (le centre de l'arène), `g.Clock`, `g.Count`, `g.Kills`, `g.Data` (ce que le jeu veut retenir), `g.Players()`, `g.Alive(p)`, `g.Team(p)`, `g.Mates(n)`, `g.Ring(i, rayon)`, `g.Roll(n)`, `g.Out(p, raison)` et `g.Win(texte)`. Les autres champs de `Def` : `Countdown`, `Height`, `Places`, `Mode`, `NoPvP`, `FriendlyFire`, `Endless` (pas de victoire au dernier debout), `Limit` et `Timeout`, `Start`, `Tick`, `Second`, `Respawn`.

Facultatifs aussi : `Lobby` bâtit une salle d'attente (une fois) et rend où y placer les joueurs, qui y attendent sans rien porter, sans faim ni blessure ; `Waiting` tourne chaque seconde de l'attente ; `Assign` répartit les joueurs dans les équipes au départ ; `Keep` garde en lice un joueur qui se déconnecte (il reprend sa place en revenant) ; `Late` fait entrer un nouveau venu en pleine partie dans une équipe ; `Again` ramène tout le monde en salle d'attente tant de secondes après la fin, pour une nouvelle partie (`g.Round` la numérote). `g.Members(n)` rend les pseudos encore en jeu d'une équipe, présents ou partis, et `g.Drop(pseudo, raison)` élimine un joueur parti. [`modes/fallenkingdoms`](../modes/fallenkingdoms) se sert de tout cela.

Les 31 jeux du dossier [`modes`](../modes) en sont autant d'exemples, de [`modes/pitchout`](../modes/pitchout) (une centaine de lignes) à [`modes/uhc`](../modes/uhc) ou [`modes/bedwars`](../modes/bedwars).

Un mode de jeu installé depuis la bibliothèque (dossier `mods`) s'héberge comme ceux du jeu.

## Publier un mod dans la bibliothèque

Avec l'outil de publication d'Epicube Hub, depuis le dossier du mod ou son archive :

```bash
epicube-hub-publish --server https://epicube.ch mod chemin/vers/mon-mod
```

Publier le même mod avec une nouvelle version le met à jour ; les joueurs voient *Mettre à jour*.

## Sécurité

Un mod reçu d'un serveur s'exécute sur l'ordinateur du joueur : il tourne donc dans un **bac à sable** WebAssembly. Il n'a accès ni aux fichiers, ni au réseau, ni au système, ni aux variables d'environnement. Il ne peut agir que par les fonctions de cette page. Sa mémoire est bornée à 512 Mo. Un programme qui met trop de temps à répondre est interrompu : 100 ms par événement côté serveur, 1 s par commande, 20 ms côté écran. Ce temps est celui que le programme calcule (le temps de son fil, sans le travail du jeu qui lui répond, jusqu'à vingt secondes par appel) ; un programme resté sous son temps en met le huitième de côté, et y puise pour un appel plus long de temps en temps, jusqu'à cinq fois son temps. Interrompu en route, il est relancé de zéro à l'appel suivant (ses variables repartent de leur valeur de départ ; sa mémoire enregistrée, `StoreGet`, reste), sans refaire ses déclarations de commandes, de blocs ou d'objets ; interrompu trois fois de suite sans un appel réussi, il se repose 15 s avant de réessayer, puis deux fois plus longtemps à chaque nouvel échec (10 min au plus). L'archive reçue est vérifiée par son empreinte SHA-256 avant d'être lue.

Un mod qui échoue est signalé dans le journal (`[mod nom] ...`) et le jeu continue. Le programme compilé est gardé en cache (dossier de cache du système, `epicube-craft/wasm`) : le premier chargement d'un mod prend quelques secondes, les suivants sont immédiats.

## Limites actuelles

- Une créature de mod a le comportement d'une créature du jeu : elle n'a pas sa propre intelligence. Elle est enregistrée avec le monde ; si son mod n'est plus là, elle disparaît.
- Un bloc de mod est un cube ou une plante ; il n'ouvre pas de fenêtre de rangement comme un coffre.
- Les mods écrits en Lua avant le passage à Go ne sont plus lus (le journal dit qu'ils n'ont aucun programme) : il faut les réécrire en Go.

# Plugins

Un plugin ne vit que **sur le serveur**. Il règle la façon dont le serveur se déroule : message d'accueil, modération du chat, commandes d'administration, annonces, économie, statistiques. C'est l'équivalent des plugins Paper et Spigot de Minecraft.

Les joueurs ne reçoivent rien et n'ont rien à installer : un plugin marche avec un jeu tout neuf. Pour la même raison, il ne peut rien ajouter que le joueur devrait voir. Pas de bloc, d'objet, de recette, de créature ni de fenêtre : c'est le rôle d'un [mod](mods.md). Un plugin qui essaie reçoit une erreur claire dans le journal du serveur.

La vue d'ensemble est dans [Modifier le jeu](modifier-le-jeu.md).

## Installer un plugin

Déposez le dossier du plugin (ou son archive `.zip`) dans le dossier `plugins`, à côté de `epicube-craft-server` (ou du jeu, pour une partie hébergée depuis le jeu), puis redémarrez le serveur.

Les commandes `/plugins` et `/mods` listent ce qui tourne sur le serveur, avec les versions.

Un mod déposé par erreur dans `plugins` (ou l'inverse) n'est pas chargé, et le journal dit où il doit aller.

## Contenu d'un plugin

```text
mon-plugin/
  plugin.json     identité du plugin
  plugin.wasm     le programme, en Go
  config.json     (facultatif) réglages par défaut
  main.go         les sources (non lues par le serveur)
```

`plugin.json` a la même forme que le `mod.json` d'un mod, `depends` compris (un plugin peut dépendre d'un mod, ou d'un autre plugin) :

```json
{
  "id": "mon-plugin",
  "name": "Mon plugin",
  "version": "1.0.0",
  "description": "Ce que fait le plugin, en une phrase.",
  "author": "Moi"
}
```

## Écrire un plugin en Go

Partez du modèle [`modeles/plugin-go`](../modeles/plugin-go) : copiez le dossier, changez l'`id` de `plugin.json`, modifiez `main.go`, puis lancez `construire.sh` (ou `construire.bat`). Il faut [Go](https://go.dev/dl/) 1.24 ou plus. Le programme obtenu s'appelle `plugin.wasm`.

```go
package main

import (
	"strings"

	"github.com/Louisdelez/epicube-craft/kit-go/server"
)

func main() {}

func init() {
	server.Start(func() {
		accueil := server.ConfigText("accueil", "Bienvenue, {joueur} !")

		server.OnJoin(func(p server.Player) {
			p.Tell(strings.ReplaceAll(accueil, "{joueur}", p.Name))
		})

		server.Command("annonce", "Affiche un message à tous", func(p server.Player, args string) string {
			if !p.IsOp() {
				return "Réservé aux opérateurs."
			}
			server.Announce(args)
			return ""
		})
	})
}
```

Un plugin utilise le même kit que le côté serveur d'un mod, [`kit-go/server`](../kit-go/server) : tous les événements (`OnJoin`, `OnChat`, `OnBreak`, `OnHit`, `OnDeath`, `OnTick`...), les commandes, le monde (`BlockAt`, `SetBlock`, `Fill`, `Spawn`, `Explode`...), les joueurs (`Tell`, `Give`, `Teleport`, `Kick`, `SetMode`, `IsOp`...), la mémoire (`StoreGet`, `StoreSet`) et le journal (`Log`). La liste complète est dans [Mods](mods.md#côté-serveur-kit-goserver).

Ce qu'un plugin ne peut pas appeler : `RegisterBlock`, `RegisterItem`, `Shaped`, `Smelt`, `AddOre`, `RegisterMob` (du contenu), et `Player.Send` (il n'a pas de côté écran).

## Réglages de l'administrateur

Un plugin (ou un mod) peut porter un `config.json`, ses réglages par défaut :

```json
{
  "accueil": "Bienvenue sur le serveur, {joueur} !",
  "mots_interdits": ["triche", "hack"],
  "annonce_ops_seulement": true
}
```

Au premier lancement, le serveur le recopie dans `plugins/config/<id>.json` (`mods/config/<id>.json` pour un mod). L'administrateur change ce fichier-là, sans toucher au plugin : une mise à jour du plugin ne l'écrase pas. Une clé absente de son fichier garde la valeur par défaut.

| Fonction | Rend |
|---|---|
| `ConfigText(clé, défaut)` | un texte |
| `ConfigNum(clé, défaut)` | un nombre |
| `ConfigBool(clé, défaut)` | oui ou non |
| `ConfigList(clé)` | une liste de textes (`["a", "b"]`) |
| `ConfigJSON(clé)` | la valeur brute en JSON, pour un objet à lire soi-même (`encoding/json`) |
| `ConfigKeys()` | les clés présentes |

## Parler aux mods et aux autres plugins

Un plugin et des mods peuvent travailler ensemble :

- `server.Emit("mon-plugin:annonce", texte)` prévient tous les autres. L'événement est remis une fois l'appel en cours terminé.
- `server.OnEvent("mon-plugin:annonce", func(texte, de string) { ... })` écoute ; `de` est l'identifiant de l'émetteur.
- `server.Loaded("economie")` dit si un mod ou un plugin est chargé, et en quelle version ; `LoadedAll()` les donne tous.
- `"depends": {"economie": ">=2.0"}` dans `plugin.json` le fait charger après celui dont il a besoin, et pas du tout s'il manque.

Prenez l'habitude de préfixer le nom d'un événement par l'identifiant de celui qui l'émet (`mon-plugin:...`).

## Mémoire

`StoreGet`, `StoreSet` et `StoreDelete` gardent des textes avec le monde, dans le dossier `plugins` de la sauvegarde. Chaque plugin a sa propre mémoire, séparée de celle des mods.

## Sécurité

Un plugin tourne dans le même bac à sable WebAssembly qu'un mod : pas d'accès aux fichiers, au réseau ni au système, 512 Mo de mémoire au plus, 100 ms par événement et 1 s par commande. Un plugin qui échoue est signalé dans le journal (`[plugin nom] ...`) et le serveur continue.

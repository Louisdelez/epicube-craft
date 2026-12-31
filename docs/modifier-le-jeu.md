# Modifier le jeu

Comme Minecraft, Epicube Craft se modifie par la communauté. Il existe quatre sortes de modifications, selon ce qu'elles changent et où elles tournent.

| Sorte | Où elle tourne | Ce qu'elle change | Langage | Dossier | Page |
|---|---|---|---|---|---|
| **Mod** | sur le serveur **et** chez chaque joueur | le jeu lui-même : blocs, objets, recettes, minerais, créatures, règles, commandes, fenêtres, sons, modes de jeu | **Go**, ou **Rust** pour les cas très exigeants | `mods` | [Mods](mods.md) |
| **Plugin** | sur le serveur **seulement** | l'administration d'un serveur : accueil, modération, commandes, annonces, économie | **Go**, ou **Rust** | `plugins` | [Plugins](plugins.md) |
| **Extension** | chez le joueur **seulement** | ce que voit le joueur : boussole, compteurs, vision nocturne, plans de construction | **Go**, ou **Rust** | `extensions` | [Extensions](extensions.md) |
| **Pack de ressources** | chez le joueur | les textures, les modèles et les sons | aucun : des images et des sons | `packs` | [Ressources](ressources.md#packs-de-ressources) |

- Un **mod** est l'équivalent d'un mod NeoForge ou Fabric. Un serveur envoie ses mods aux joueurs qui le rejoignent : ils n'ont rien à installer. En solo, on joue avec les mods installés chez soi.
- Un **plugin** est l'équivalent d'un plugin Paper ou Spigot. Les joueurs n'en reçoivent rien et n'en savent rien : il ne peut ni ajouter de contenu ni dessiner à l'écran.
- Une **extension** est l'équivalent d'un mod « côté client » (Sodium, un minuteur...). Elle marche sur tous les serveurs, et le serveur n'en sait rien. Elle ne peut que lire et dessiner, jamais agir sur le monde.
- Un **pack de ressources** est l'équivalent d'un pack de ressources de Minecraft : une texture par fichier, des sons du même nom.

## Go, ou Rust pour les cas exigeants

Les mods, les plugins et les extensions sont compilés en **WebAssembly**. Le jeu les exécute dans un bac à sable, sans accès aux fichiers, au réseau ni au système. C'est ce qui permet à un serveur d'envoyer ses mods aux joueurs sans danger.

- **Go** est le langage de tous les jours. Il est simple à apprendre, se compile en une seconde et a une vraie bibliothèque standard (texte, tri, nombres, JSON...). Un programme Go pèse environ 2 Mo.
- **Rust** sert aux cas très exigeants, qui ont besoin de chaque microseconde ou de chaque octet : des milliers de calculs par tick ou par image, de grosses structures de données, un programme de quelques dizaines de Ko. Il demande plus de travail. Les mods, les plugins et les extensions peuvent tous s'écrire en Rust.

Les deux langages ont accès aux mêmes possibilités, par un kit :

| Kit | Pour | Où |
|---|---|---|
| `github.com/Louisdelez/epicube-craft/kit-go` | mods, plugins, extensions en Go | [`kit-go`](../kit-go) |
| `epicube-mod` | mods, plugins, extensions en Rust | [`modkit`](../modkit) |

## Les modèles

Chaque modèle est un dossier complet, prêt à copier, renommer et modifier. Il contient un fichier qui le construit (`construire.sh` sous macOS et Linux, `construire.bat` sous Windows).

| Modèle | Sorte | Ce qu'il montre |
|---|---|---|
| [`modeles/mod-go`](../modeles/mod-go) | mod en Go | un minerai d'ambre semé dans le monde, sa gemme, une recette, une cuisson, une commande, un compte gardé avec le monde, un réglage de l'hôte, un compteur à l'écran du joueur |
| [`modeles/mod-rust`](../modeles/mod-rust) | mod en Rust | le même mod, écrit en Rust (`serveur/` et `client/`) |
| [`modeles/plugin-go`](../modeles/plugin-go) | plugin en Go | message d'accueil, mots interdits dans le chat, `/annonce` pour les opérateurs, réglages de l'administrateur (`config.json`) |
| [`modeles/plugin-rust`](../modeles/plugin-rust) | plugin en Rust | le même plugin, écrit en Rust |
| [`modeles/extension-go`](../modeles/extension-go) | extension en Go | une horloge à l'écran, avec un réglage (afficher les secondes) |
| [`modeles/extension-rust`](../modeles/extension-rust) | extension en Rust | la même extension, écrite en Rust |
| [`modeles/pack-de-ressources`](../modeles/pack-de-ressources) | pack de ressources | l'herbe, la terre, la pierre taillée, une pomme, un clic de menu |

D'autres exemples :

- [`exemples/mods/bienvenue`](../exemples/mods/bienvenue) : un tout petit mod en Go ;
- [`exemples/mods/rubis`](../exemples/mods/rubis) : un gros mod en Rust qui utilise tout ;
- [`exemples/extensions/barre-de-vie`](../exemples/extensions/barre-de-vie) : une extension en Go ;
- les 31 modes de jeu du dossier [`modes`](../modes) (UHC, Bed Wars, Sky Wars...), tous des mods en Go ;
- les extensions du jeu, dans [`extensions-du-jeu`](../extensions-du-jeu) (boussole, visée, plans de construction...), en Go.

## Construire

**Go** : installez [Go](https://go.dev/dl/) 1.24 ou plus récent, puis lancez `construire.sh` (ou `construire.bat`) dans le dossier. La première fois, Go télécharge le kit. Le programme obtenu s'appelle `mod.wasm`, `plugin.wasm` ou `extension.wasm`, selon la sorte. La commande sous-jacente :

```bash
GOOS=wasip1 GOARCH=wasm go build -buildmode=c-shared -trimpath -ldflags="-s -w" -o mod.wasm .
```

**Rust** : installez [Rust](https://rustup.rs) et sa cible WebAssembly, puis lancez `construire.sh` (ou `construire.bat`). Un mod donne `serveur.wasm` et `client.wasm`, un plugin `plugin.wasm`, une extension `extension.wasm` :

```bash
rustup target add wasm32-unknown-unknown
```

Dans ce dépôt, `scripts/construire-go.sh` reconstruit tous les programmes Go (modes de jeu, extensions du jeu, modèles, exemples, essais), ou seulement les dossiers qu'on lui donne. Le dépôt garde les `.wasm` construits : on peut compiler le jeu et passer ses essais sans Go.

## Installer

| Sorte | Dans le jeu | À la main |
|---|---|---|
| Mod | **Paramètres → Mods** (bibliothèque d'Epicube Hub) | le dossier ou le `.zip` dans `mods`, à côté du jeu ou du serveur |
| Plugin | — | le dossier ou le `.zip` dans `plugins`, à côté du serveur |
| Extension | **Paramètres → Extensions** (bibliothèque, *Créer*) | le dossier ou le `.zip` dans `extensions`, à côté du jeu |
| Pack de ressources | **Paramètres → Packs de ressources** (*Créer*) | le dossier ou le `.zip` dans `packs`, à côté du jeu |

Pendant qu'on écrit une modification, on laisse son dossier tel quel : le jeu le lit directement. Pour la distribuer, on zippe le dossier.

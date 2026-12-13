# Modèles

Des dossiers complets, prêts à copier, renommer et modifier, pour chaque sorte de modification du jeu. La vue
d'ensemble est dans [docs/modifier-le-jeu.md](../docs/modifier-le-jeu.md).

| Dossier | Sorte | Tourne | Langage | Documentation |
|---|---|---|---|---|
| `mod-go` | mod | serveur et joueur | Go | [docs/mods.md](../docs/mods.md) |
| `mod-rust` | mod | serveur et joueur | Rust | [docs/mods.md](../docs/mods.md#un-mod-en-rust) |
| `plugin-go` | plugin | serveur seulement | Go | [docs/plugins.md](../docs/plugins.md) |
| `plugin-rust` | plugin | serveur seulement | Rust | [docs/plugins.md](../docs/plugins.md#écrire-un-plugin-en-rust) |
| `extension-go` | extension | joueur seulement | Go | [docs/extensions.md](../docs/extensions.md) |
| `extension-rust` | extension | joueur seulement | Rust | [docs/extensions.md](../docs/extensions.md#écrire-une-extension-en-rust) |
| `pack-de-ressources` | pack de ressources | joueur | aucun | [docs/ressources.md](../docs/ressources.md#packs-de-ressources) |

Pour un modèle en Go : installez [Go](https://go.dev/dl/) 1.24 ou plus, puis lancez `construire.sh` (macOS, Linux) ou
`construire.bat` (Windows) dans le dossier. Pour un modèle en Rust : installez [Rust](https://rustup.rs) et
`rustup target add wasm32-unknown-unknown`, puis `construire.sh`.

Copiez ensuite le dossier dans `mods`, `plugins`, `extensions` ou `packs`, à côté du jeu ou du serveur.

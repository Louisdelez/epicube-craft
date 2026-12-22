# Compiler et distribuer

## Prérequis

- [Rust](https://rustup.rs). Le projet fixe sa version (1.98) dans `rust-toolchain.toml` : `rustup` l'installe tout seul au premier `cargo`. Les versions plus récentes refusent pour l'instant une dépendance de la fenêtre macOS.
- **Windows** : les outils de compilation C++ de Visual Studio (proposés par l'installateur de Rust).
- **Linux** : un compilateur C, `pkg-config` et les en-têtes de la bibliothèque son ALSA.

  | Distribution | Commande |
  |---|---|
  | Debian, Ubuntu | `sudo apt install build-essential pkg-config libasound2-dev` |
  | Fedora | `sudo dnf install gcc pkgconf-pkg-config alsa-lib-devel` |
  | Arch | `sudo pacman -S base-devel alsa-lib` |

- **macOS** : les outils de ligne de commande Xcode (`xcode-select --install`).
- **Go** (facultatif) : seulement pour reconstruire les modes de jeu, les extensions du jeu, les modèles et les exemples écrits en Go. Le dépôt garde leurs `.wasm` construits : le jeu et ses tests n'en ont pas besoin. Avec [Go](https://go.dev/dl/) 1.24 ou plus, `sh scripts/construire-go.sh` les reconstruit tous, ou `sh scripts/construire-go.sh modes/uhc` un seul. Le fichier `go.work` à la racine fait compiler ces programmes avec le kit du dépôt (`kit-go`), et non celui publié.

## Compiler et lancer

```bash
cargo run --release -p client
```

```bash
cargo run --release -p server -- --world monde
```

Les exécutables sont dans `target/release/` : `epicube-craft` et `epicube-craft-server`. La version finale est compilée avec l'optimisation globale (LTO), ce qui prend plusieurs minutes ; pour itérer, `cargo run -p client` suffit.

Le jeu lit `audio/`, `assets/` et `saves/` dans le dossier courant ; s'il n'y trouve pas `audio/`, il se place à côté de son exécutable, ou dans le projet qui l'a compilé.

## Produire une version à distribuer

| Système | Commande | Résultat |
|---|---|---|
| macOS, Linux | `sh scripts/empaqueter.sh` | `dist/epicube-craft-<système>-<processeur>/` et son `.tar.gz` |
| Windows | `scripts\empaqueter.ps1` | `dist\epicube-craft-windows-x86_64\` et son `.zip` |

Chaque dossier contient le jeu, le serveur dédié, les sons, les modes de jeu, les extensions du jeu, les modèles pour [modifier le jeu](modifier-le-jeu.md) et un fichier `LISEZ-MOI.txt`.

Un exécutable se compile sur le système auquel il est destiné. La recette `.github/workflows/build.yml` le fait automatiquement sur les trois systèmes à chaque envoi sur GitHub : elle lance les tests, empaquette, et publie les archives comme *artifacts* de l'exécution.

Pour publier une version, posez une étiquette et envoyez-la : la recette ajoute les archives des trois systèmes à la release du même nom.

```bash
git tag v0.9.1
```

```bash
git push origin v0.9.1
```

## Tests

```bash
cargo test --workspace
```

Les tests couvrent la génération du monde, les circuits, la ferme, le combat, les armures, les modes de jeu, les commandes, le chat vocal, les formats de sauvegarde, les modèles d'objets et leur aller-retour Blockbench, et la présence de tous les sons que le jeu demande.

Deux mesures se lancent à la demande :

```bash
cargo test --release -p server -- --ignored --nocapture vitesse
```

```bash
cargo test --release -p client -- --ignored --nocapture vitesse
```

## Mesurer les performances

```bash
EPICUBE_FULL=1 EPICUBE_BENCH=10 ./target/release/epicube-craft --solo --world mesure
```

Le jeu laisse le monde se charger, mesure pendant dix secondes en cadence libre, puis affiche les images par seconde (moyenne et pires images) et le temps passé dans chaque étape d'une image.

## Variables de développement

| Variable | Effet |
|---|---|
| `EPICUBE_DEMO=<nom>` | ouvre la partie dans une situation préparée : `inventaire`, `armes`, `armure`, `creatif`, `chat`, `infos`, `village`, `circuits`, `ferme`, `grotte`, `abime`, `zenith`, `lointain`, `marche`, `construction`, `lave`, `effets`, `feu`, `orage`, `neige`, `parametres`, `bannieres`, `metier`... |
| `EPICUBE_DEMO='commandes:/a;@8;/b'` | des commandes au lancement ; `@8` : les suivantes huit secondes après l'arrivée dans la partie. Après un `@`, des gestes du joueur aussi : `#touche KeyE` (`Digit1`, `Escape`, `Backspace`...), `#souris 640,360` (en pixels, gardée ensuite), `#clic`, `#clic-droit`, `#molette 1`, `#texte lingot`, `#photo fichier.png` (une capture de l'image). De quoi regarder un écran ou une extension sans les mains |
| `EPICUBE_EXTENSIONS=<id>,<id>` | allume ces extensions pour la session (`visee,effets,inventaire`), sans rien écrire dans les réglages |
| `EPICUBE_REGARD=<lacet>,<tangage>` | oriente le regard au départ, en degrés (`0,-20` : droit devant, un peu vers le bas) |
| `EPICUBE_PHOTO=<fichier.png>` | enregistre l'image du jeu après `EPICUBE_PHOTO_DELAI` secondes (10 par défaut), puis quitte |
| `EPICUBE_BENCH=<secondes>` | mode mesure (voir ci-dessus) |
| `EPICUBE_DEBIT=1` | écrit chaque seconde le débit reçu du serveur (moyenne sur dix secondes) ; avec `EPICUBE_SOLO_RESEAU=1`, une partie seule passe tout par le réseau, comme en ligne |
| `EPICUBE_FULL=1` | avec la mesure : passe en plein écran |
| `EPICUBE_CHRONO_SERVEUR=1` | toutes les 200 ticks, le serveur écrit le temps moyen de chaque étape de son tick, et combien de créatures vivent dans la distance de simulation |
| `EPICUBE_TICK_PARTAGE=1` (ou `0`) | partage la boucle des créatures entre plusieurs fils (ou jamais), quoi que dise le réglage « Tick partagé » ; seul moyen de l'activer pour un serveur seul. Le résultat est le même sur un fil ou sur plusieurs |
| `EPICUBE_BACKEND=vulkan` \| `metal` \| `auto` | choisit le moteur graphique (Vulkan d'abord par défaut, puis celui du système) |
| `RUST_LOG=warn` | affiche les journaux du moteur graphique |

Sous Windows, le jeu n'ouvre pas de fenêtre de terminal ; lancé depuis un terminal, il y écrit tout de même ses messages.

## Limites connues

- Le jeu est développé sur macOS. Les versions Windows et Linux compilent, mais n'ont pas encore été essayées en jeu.
- Sur macOS, l'exécutable n'est ni signé ni empaqueté en application (`.app`).
- En fenêtre, macOS peut plafonner l'affichage à la fréquence de l'écran même synchro verticale coupée ; le plein écran lève cette limite.

## Les autres plateformes

Le navigateur, les téléphones et tablettes (iOS, Android), l'Apple TV et Roblox sont en pause : leur code et leur façon de les compiler sont rangés dans leurs propres dépôts, figés à la version 0.20.3 (voir [la hiérarchie des dépôts](../README.md#hiérarchie-des-dépôts)). Ce dépôt ne compile que pour Windows, macOS et Linux.

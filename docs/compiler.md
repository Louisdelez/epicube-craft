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

Chaque dossier contient le jeu, le serveur dédié, les sons et un fichier `LISEZ-MOI.txt`.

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
| `EPICUBE_REGARD=<lacet>,<tangage>` | oriente le regard au départ, en degrés (`0,-20` : droit devant, un peu vers le bas) |
| `EPICUBE_PHOTO=<fichier.png>` | enregistre l'image du jeu après `EPICUBE_PHOTO_DELAI` secondes (10 par défaut), puis quitte |
| `EPICUBE_BENCH=<secondes>` | mode mesure (voir ci-dessus) |
| `EPICUBE_FULL=1` | avec la mesure : passe en plein écran |
| `EPICUBE_BACKEND=vulkan` \| `metal` \| `auto` | choisit le moteur graphique (Vulkan d'abord par défaut, puis celui du système) |
| `RUST_LOG=warn` | affiche les journaux du moteur graphique |

Sous Windows, le jeu n'ouvre pas de fenêtre de terminal ; lancé depuis un terminal, il y écrit tout de même ses messages.

## Limites connues

- Le jeu est développé sur macOS. Les versions Windows et Linux compilent, mais n'ont pas encore été essayées en jeu.
- Sur macOS, l'exécutable n'est ni signé ni empaqueté en application (`.app`).
- En fenêtre, macOS peut plafonner l'affichage à la fréquence de l'écran même synchro verticale coupée ; le plein écran lève cette limite.

## Android

Epicube Craft tourne sur les téléphones, les tablettes et les téléviseurs Android (Android 8 et suivants). L'application est le même jeu que sur ordinateur : le paquet `android` n'est qu'un point d'entrée qui lance le paquet `client`.

Il faut le SDK et le NDK d'Android, `cargo-apk`, les cibles de Rust et Java 17 (il ne sert qu'à signer l'application) :

```bash
cargo install cargo-apk
rustup target add aarch64-linux-android x86_64-linux-android
brew install openjdk@17
sh scripts/android.sh --release
```

Le résultat est `target/release/apk/epicube-craft-android.apk`. Il contient le jeu pour les processeurs ARM (les appareils) et x86_64 (les émulateurs), et une archive des sons et des modes de jeu que l'application sort à son premier lancement, dans son dossier privé ; les réglages, les mondes et le skin y sont gardés aussi.

- **Commandes.** Le pouce gauche déplace (un manche apparaît sous le doigt ; poussé à fond vers l'avant, on court), le reste de l'écran tourne le regard, et des boutons font sauter, frapper, utiliser, s'accroupir, ouvrir le sac, le chat, la pause et changer de vue. Toucher une case de la barre rapide la choisit. Dans les menus, le doigt tient lieu de souris. `EPICUBE_TACTILE=1` essaie ces commandes sur un ordinateur, la souris tenant lieu de doigt.
- **Signature.** Sans rien dire, l'application est signée avec la clé de mise au point d'Android : de quoi l'installer sur ses appareils, pas la publier. Pour un store : `EPICUBE_CLE=chemin/vers/cle.jks EPICUBE_CLE_PASSE=... sh scripts/android.sh --release`.
- **Clavier à l'écran.** Toucher un champ de saisie (recherche, pseudo, message) fait monter un clavier dessiné par le jeu ; le chat le fait monter tout seul. Il sert aussi à la manette.
- **Manette et télévision.** L'application paraît dans le lanceur d'Android TV. Une manette joue comme sur ordinateur (voir [le guide du joueur](jouer.md)) ; avec une simple télécommande, la croix pousse le curseur des menus et le bouton central clique. Les manches arrivent par un correctif de `winit` gardé dans `vendor/winit` (chercher « Epicube Craft ») : sans lui, Android les présente comme de faux doigts.

## Navigateur (application web)

Epicube Craft tourne aussi dans un navigateur, sans rien installer, et s'installe comme une application (PWA) sur ordinateur, téléphone, tablette — iPhone et iPad compris. C'est le même jeu, compilé en WebAssembly ; le paquet `web` n'est qu'un point d'entrée et `web/page/` la page qui le charge.

```bash
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli   # à la version de wasm-bindgen inscrite dans Cargo.lock
sh scripts/web.sh
```

Le résultat est le dossier `dist/web/`, servi à la racine de https://craft.epicube.ch (voir [Mettre le jeu web en ligne](#mettre-le-jeu-web-en-ligne)). `EPICUBE_ESSAI=1 sh scripts/web.sh` construit plus vite, pour essayer une modification ; la page ouverte avec `?essai` continue de tourner en arrière-plan, pour les essais automatiques.

Ce qui change dans un navigateur :

- **On rejoint, on n'héberge pas.** Un navigateur ne peut ni ouvrir un port ni faire tourner le serveur du jeu : pas de partie solo ni de « + ». Les parties se rejoignent par la passerelle WebSocket du Hub (`/api/relay/ws`), qui fait suivre les octets à la partie.
- **Le compte** est celui du site d'Epicube Hub : connecté au site, on l'est dans le jeu.
- **Les réglages et le skin** sont gardés par le navigateur ; les sons arrivent du site après le premier geste du joueur (les navigateurs l'exigent).
- **Les mods** : les blocs, objets, textures et scripts Lua fonctionnent (Lua tourne dans la page, par `web/page/lua.js` et fengari) ; les mods en Rust (WebAssembly) ne tournent pas. `web/page/fengari-web.js` est fengari 0.1.4 (licence MIT), avec une retouche : son seul `Function("…")` est devenu une fonction ordinaire, pour respecter la politique de sécurité du site, qui interdit d'évaluer du texte.
- **Le micro** est celui de la page : le navigateur demande son accord au joueur quand il active le chat vocal.
- **Rendu** : WebGL 2.

## iPhone et iPad

L'application iPhone et iPad est le même jeu que sur ordinateur, avec les commandes tactiles : elle héberge des parties, joue en solo et rejoint les parties en ligne. Il faut Xcode (pour le SDK d'iOS) et les cibles de Rust :

```bash
rustup target add aarch64-apple-ios x86_64-apple-ios aarch64-apple-ios-sim
sh scripts/ios.sh                # l'application pour les appareils
sh scripts/ios.sh --simulateur   # pour le simulateur de ce Mac : installée et lancée s'il est ouvert
```

Le résultat est `dist/ios/Epicube Craft.app` et `dist/epicube-craft-ios.ipa`. `ios/Info.plist` est la fiche de l'application (nom, orientation paysage, micro, icônes).

- **Dossiers.** Une application iOS ne peut rien écrire chez elle : les mondes, les réglages et le skin vont dans son dossier de documents (visible dans l'app Fichiers) ; les sons et les modes de jeu, livrés dans l'application, y sont reliés à chaque lancement.
- **Encoche.** Les commandes tactiles restent dans la zone sûre de l'écran.
- **Signature.** Apple n'installe que des applications signées, et le `.ipa` produit ne l'est pas. Pour ses propres appareils, un identifiant Apple gratuit suffit (l'application est à renouveler tous les 7 jours) : `EPICUBE_SIGNATURE="Apple Development: …" EPICUBE_PROFIL=profil.mobileprovision sh scripts/ios.sh`, ou un outil comme AltStore ou Sideloadly, qui signe le `.ipa` avec l'identifiant de celui qui l'installe. L'App Store et TestFlight demandent le programme payant d'Apple.
- **Manette.** Une manette reliée à l'iPhone ou à l'iPad est reconnue toute seule, comme sur ordinateur.
- **Ce qui manque encore.** Les mods en Rust (Apple interdit de compiler du code sur l'appareil).

## Apple TV

L'application Apple TV est encore le même jeu, piloté à la manette ou à la télécommande :

```bash
rustup target add aarch64-apple-tvos
sh scripts/tvos.sh                # l'application pour l'Apple TV
sh scripts/tvos.sh --simulateur   # pour le simulateur de ce Mac
```

Le résultat est `dist/tvos/Epicube Craft.app` et `dist/epicube-craft-tvos.ipa`, à signer comme l'application iOS. Sur un Mac à processeur Intel, le simulateur demande un Rust « nightly » et ses sources (`rustup toolchain install nightly --component rust-src`) : Rust ne livre pas cette cible toute faite.

- **Commandes.** Une manette joue comme sur ordinateur. La télécommande de l'Apple TV pousse le curseur des menus avec sa surface tactile, clique en appuyant, et revient en arrière avec lecture/pause ; pour jouer vraiment, il faut une manette. Quand un champ attend du texte, le clavier du jeu monte à l'écran.
- **Bibliothèques retouchées.** Les bibliothèques de fenêtre, de rendu, de son et d'accès au système ne connaissaient pas l'Apple TV. Des copies retouchées vivent dans `vendor/` et remplacent les originales (`[patch.crates-io]` dans `Cargo.toml`, qui dit pour chacune ce qui change) : pour l'essentiel, « iOS » y devient « iOS ou tvOS », et les appels propres à l'iPhone (barre d'état, orientation, toucher multiple) sont écartés.
- **Ce qui manque encore.** Les mods en Rust, le micro (l'Apple TV n'en a pas), et l'icône à étages qu'exige l'App Store de l'Apple TV.

L'application web reste le moyen le plus simple sur iPhone et iPad : dans Safari, « Sur l'écran d'accueil ».

## Mettre le jeu web en ligne

Le jeu web vit sur https://craft.epicube.ch. Tout ce qu'il faut est dans ce dépôt, sous `deploy/epic-01/web/` :

- `Dockerfile`, `nginx.conf` : une image nginx qui ne contient que `dist/web/` ;
- `compose.yml`, `epicube-craft-web.service`, `installer-web.sh` : le service sur Epic-01 (`10.0.0.4:30891`) ;
- `craft.epicube.ch.nginx.conf` : le site sur le frontal (le VPS), qui ajoute HTTPS et la politique de sécurité,
  et relaie `/api/` vers Epicube Hub (comptes, annuaire, passerelle des parties).

Epic-01 ne compile rien : l'image est bâtie sur un poste de travail, déposée, puis chargée.

```bash
sh scripts/web.sh
docker build --platform linux/amd64 --build-context jeu=dist/web -t epicube-craft-web:AAAAMMJJ deploy/epic-01/web
docker save epicube-craft-web:AAAAMMJJ | gzip > epicube-craft-web-AAAAMMJJ.tar.gz
scp epicube-craft-web-AAAAMMJJ.tar.gz deploy/epic-01/web/compose.yml deploy/epic-01/web/epicube-craft-web.service deploy/epic-01/web/installer-web.sh epic-01:web-depot/
ssh -t epic-01 'cd ~/web-depot && sudo sh installer-web.sh epicube-craft-web-AAAAMMJJ.tar.gz AAAAMMJJ'
```

Le script garde l'ancienne image et la remet en service si la nouvelle ne répond pas. Sur le frontal, à faire
une fois : l'enregistrement DNS `craft` vers le VPS, le certificat (`certbot certonly --webroot`), le site nginx,
et `craft.epicube.ch` dans la règle `HostSNI` d'epicube.ch de l'aiguillage TLS (Traefik).

#!/bin/sh
# Les images et les sons de l'experience Roblox, tires de ceux du jeu :
#   dist/roblox/planche-N.png  les planches a envoyer a Roblox (voir docs/roblox.md, « Les textures ») ;
#   dist/roblox/images/        chaque tuile a part, pour les essais dans Studio ;
#   dist/roblox/planche-modeles.png, planche-modeles2.png  les creatures et le joueur (seize modeles par planche) ;
#   dist/roblox/sons/          les bruitages mis bout a bout, les ambiances et les musiques ;
#   roblox/src/commun/Textures.luau, Modeles.luau, Police.luau, Sons.luau  ou trouver chaque chose.
# Sur un Mac ou Roblox Studio est installe, tout est aussi copie dans son dossier de contenu : Studio les
# lit la avant qu'ils soient envoyes a Roblox.
set -e
cd "$(dirname "$0")/.."
cargo test -p client --lib ecrire_les_images_roblox -- --ignored --quiet
cargo test -p client --lib ecrire_les_sons_roblox -- --ignored --quiet
cargo test -p client --lib ecrire_les_objets -- --ignored --quiet
contenu="/Applications/RobloxStudio.app/Contents/Resources/content"
if [ -d "$contenu" ]; then
	rm -rf "$contenu/textures/epicube" "$contenu/sounds/epicube"
	mkdir -p "$contenu/textures/epicube" "$contenu/sounds/epicube"
	cp dist/roblox/images/*.png dist/roblox/planche-*.png "$contenu/textures/epicube/"
	cp dist/roblox/sons/* "$contenu/sounds/epicube/"
	echo "Images et sons copies pour Studio : $contenu"
fi

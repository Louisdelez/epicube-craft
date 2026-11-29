#!/bin/sh
# Les images de l'experience Roblox, tirees des vraies textures du jeu :
#   dist/roblox/planche-N.png  les planches a envoyer a Roblox (voir docs/roblox.md, « Les textures ») ;
#   dist/roblox/images/        chaque tuile a part, pour les essais dans Studio ;
#   roblox/src/commun/Textures.luau  ou trouver chaque tuile.
# Sur un Mac ou Roblox Studio est installe, les images sont aussi copiees dans son dossier de contenu :
# Studio les lit la avant que les planches soient envoyees.
set -e
cd "$(dirname "$0")/.."
cargo test -p client --lib ecrire_les_images_roblox -- --ignored --quiet
studio="/Applications/RobloxStudio.app/Contents/Resources/content/textures"
if [ -d "$studio" ]; then
	rm -rf "$studio/epicube"
	mkdir -p "$studio/epicube"
	cp dist/roblox/images/*.png dist/roblox/planche-*.png "$studio/epicube/"
	echo "Images copiees pour Studio : $studio/epicube"
fi

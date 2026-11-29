#!/bin/sh
# Construit l'application iPhone et iPad d'Epicube Craft.
#
# Il faut Xcode (pour le SDK d'iOS) et les cibles de Rust :
#   rustup target add aarch64-apple-ios x86_64-apple-ios aarch64-apple-ios-sim
#
#   sh scripts/ios.sh               l'application pour les appareils : dist/ios/Epicube Craft.app et
#                                   dist/epicube-craft-ios.ipa (non signee)
#   sh scripts/ios.sh --simulateur  l'application pour le simulateur de ce Mac, installee et lancee
#                                   dans le simulateur ouvert, s'il y en a un
#
# Une application non signee ne s'installe pas telle quelle : Apple exige une signature. Pour ses propres
# appareils, un identifiant Apple gratuit suffit (l'application est a renouveler tous les 7 jours) :
#   EPICUBE_SIGNATURE="Apple Development: nom (XXXXXXXXXX)" EPICUBE_PROFIL=chemin/vers/profil.mobileprovision sh scripts/ios.sh
# ou bien on signe le .ipa avec un outil comme AltStore ou Sideloadly.
set -eu
cd "$(dirname "$0")/.."

version=$(sed -n 's/^version = "\(.*\)"/\1/p' web/Cargo.toml | head -1)
export IPHONEOS_DEPLOYMENT_TARGET=15.0

if [ "${1:-}" = "--simulateur" ]; then
    case "$(uname -m)" in arm64) cible=aarch64-apple-ios-sim ;; *) cible=x86_64-apple-ios ;; esac
    profil=debug
    cargo build -p client --target "$cible"
    out="dist/ios-simulateur/Epicube Craft.app"
else
    cible=aarch64-apple-ios
    profil=release
    cargo build --release -p client --target "$cible"
    out="dist/ios/Epicube Craft.app"
fi

rm -rf "$out"
mkdir -p "$out"
cp "target/$cible/$profil/epicube-craft" "$out/epicube-craft"
sed "s/__VERSION__/$version/g" ios/Info.plist > "$out/Info.plist"
plutil -convert binary1 "$out/Info.plist"
printf 'APPL????' > "$out/PkgInfo"
cp -R audio "$out/audio"
cp -R modes "$out/modes"
find "$out" -name .DS_Store -delete
# Les icones, aux tailles que demandent l'iPhone et l'iPad.
for i in "60x60@2x 120" "60x60@3x 180" "76x76@2x~ipad 152" "83.5x83.5@2x~ipad 167"; do
    set -- $i
    sips -z "$2" "$2" client/icon/icon-512.png --out "$out/AppIcon$1.png" >/dev/null
done

if [ "$profil" = debug ]; then
    echo "Application pour le simulateur : $out"
    if xcrun simctl list devices booted 2>/dev/null | grep -q Booted; then
        xcrun simctl install booted "$out"
        xcrun simctl launch booted ch.epicube.craft
    else
        echo "Aucun simulateur ouvert : ouvrir Simulator, puis relancer ce script."
    fi
    exit 0
fi

# Signature, si on en donne une ; sinon l'application reste a signer.
if [ -n "${EPICUBE_SIGNATURE:-}" ]; then
    [ -z "${EPICUBE_PROFIL:-}" ] || cp "$EPICUBE_PROFIL" "$out/embedded.mobileprovision"
    codesign --force --sign "$EPICUBE_SIGNATURE" --timestamp=none "$out"
fi

# Le .ipa : une archive dont le dossier Payload contient l'application.
tmp=$(mktemp -d)
mkdir "$tmp/Payload"
cp -R "$out" "$tmp/Payload/"
rm -f dist/epicube-craft-ios.ipa
(cd "$tmp" && zip -q -r -y "$OLDPWD/dist/epicube-craft-ios.ipa" Payload)
rm -rf "$tmp"
echo "Application : $out"
echo "Archive : dist/epicube-craft-ios.ipa ($(du -h dist/epicube-craft-ios.ipa | cut -f1))"

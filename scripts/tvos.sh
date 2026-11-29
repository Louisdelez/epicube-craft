#!/bin/sh
# Construit l'application Apple TV d'Epicube Craft.
#
# Il faut Xcode (pour le SDK de tvOS) et la cible de Rust : rustup target add aarch64-apple-tvos
#
#   sh scripts/tvos.sh               l'application pour l'Apple TV : dist/tvos/Epicube Craft.app et
#                                    dist/epicube-craft-tvos.ipa (non signee)
#   sh scripts/tvos.sh --simulateur  l'application pour le simulateur de ce Mac, installee et lancee
#                                    dans le simulateur ouvert, s'il y en a un
#
# Sur un Mac a processeur Intel, le simulateur demande un Rust « nightly » et ses sources
# (rustup toolchain install nightly --component rust-src) : Rust ne livre pas cette cible toute faite.
set -eu
cd "$(dirname "$0")/.."

version=$(sed -n 's/^version = "\(.*\)"/\1/p' web/Cargo.toml | head -1)
export TVOS_DEPLOYMENT_TARGET=15.0

# Sur tvOS, deux bibliotheques du systeme ne sont plus des fichiers a part : on donne a l'editeur de liens
# des bibliotheques vides du meme nom, les vraies fonctions viennent du systeme.
liens() {
    d="target/tvos-liens/$1"
    mkdir -p "$d"
    printf 'void epicube_vide(void) {}\n' > "$d/vide.c"
    xcrun --sdk "$2" clang -arch "$1" -c "$d/vide.c" -o "$d/vide.o"
    for l in dispatch BlocksRuntime; do
        rm -f "$d/lib$l.a"
        ar rcs "$d/lib$l.a" "$d/vide.o"
    done
    echo "$PWD/$d"
}

if [ "${1:-}" = "--simulateur" ]; then
    profil=debug
    out="dist/tvos-simulateur/Epicube Craft.app"
    if [ "$(uname -m)" = arm64 ]; then
        cible=aarch64-apple-tvos-sim
        RUSTFLAGS="-L native=$(liens arm64 appletvsimulator)" cargo build -p client --target "$cible"
    else
        cible=x86_64-apple-tvos
        RUSTFLAGS="-L native=$(liens x86_64 appletvsimulator)" cargo +nightly build -Zbuild-std -p client --target "$cible"
    fi
else
    cible=aarch64-apple-tvos
    profil=release
    out="dist/tvos/Epicube Craft.app"
    RUSTFLAGS="-L native=$(liens arm64 appletvos)" cargo build --release -p client --target "$cible"
fi

rm -rf "$out"
mkdir -p "$out"
cp "target/$cible/$profil/epicube-craft" "$out/epicube-craft"
sed "s/__VERSION__/$version/g" ios/Info-tvos.plist > "$out/Info.plist"
plutil -convert binary1 "$out/Info.plist"
printf 'APPL????' > "$out/PkgInfo"
cp -R audio "$out/audio"
cp -R modes "$out/modes"
find "$out" -name .DS_Store -delete

if [ "$profil" = debug ]; then
    echo "Application pour le simulateur : $out"
    tv=$(xcrun simctl list devices booted 2>/dev/null | grep "Apple TV" | head -1 | sed -E 's/.*\(([0-9A-F-]{36})\).*/\1/')
    if [ -n "$tv" ]; then
        xcrun simctl install "$tv" "$out"
        xcrun simctl launch "$tv" ch.epicube.craft
    else
        echo "Aucun simulateur d'Apple TV ouvert : en ouvrir un, puis relancer ce script."
    fi
    exit 0
fi

if [ -n "${EPICUBE_SIGNATURE:-}" ]; then
    [ -z "${EPICUBE_PROFIL:-}" ] || cp "$EPICUBE_PROFIL" "$out/embedded.mobileprovision"
    codesign --force --sign "$EPICUBE_SIGNATURE" --timestamp=none "$out"
fi
tmp=$(mktemp -d)
mkdir "$tmp/Payload"
cp -R "$out" "$tmp/Payload/"
rm -f dist/epicube-craft-tvos.ipa
(cd "$tmp" && zip -q -r -y "$OLDPWD/dist/epicube-craft-tvos.ipa" Payload)
rm -rf "$tmp"
echo "Application : $out"
echo "Archive : dist/epicube-craft-tvos.ipa ($(du -h dist/epicube-craft-tvos.ipa | cut -f1))"

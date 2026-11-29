#!/bin/sh
# Construit l'application Android d'Epicube Craft (un fichier .apk).
#
# Il faut le SDK et le NDK d'Android, cargo-apk (cargo install cargo-apk), les cibles de Rust
# (rustup target add aarch64-linux-android x86_64-linux-android) et Java 17 pour signer l'application.
#
#   sh scripts/android.sh            application de mise au point
#   sh scripts/android.sh --release  application optimisee
set -eu
cd "$(dirname "$0")/.."

: "${ANDROID_HOME:=$HOME/Library/Android/sdk}"
: "${ANDROID_NDK_ROOT:=$(ls -d "$ANDROID_HOME"/ndk/* | tail -1)}"
export ANDROID_HOME ANDROID_NDK_ROOT
# Java installe par Homebrew, s'il n'est pas deja dans le chemin.
for jdk in /usr/local/opt/openjdk@17 /opt/homebrew/opt/openjdk@17; do
    [ -x "$jdk/bin/java" ] && PATH="$jdk/bin:$PATH" && JAVA_HOME="$jdk" && export JAVA_HOME
done
export PATH

# Les sons et les modes de jeu voyagent dans une archive, que le jeu sort a son premier lancement.
mkdir -p android/assets
rm -f android/assets/donnees.zip
zip -q -r android/assets/donnees.zip audio modes -x "*.DS_Store"
echo "Archive des donnees : $(du -h android/assets/donnees.zip | cut -f1)"

# La cle qui signe une version optimisee. Celle de mise au point d'Android suffit pour essayer l'application
# sur un appareil ; pour un store, donner la sienne :
#   EPICUBE_CLE=chemin/vers/cle.jks EPICUBE_CLE_PASSE=... sh scripts/android.sh --release
export CARGO_APK_RELEASE_KEYSTORE="${EPICUBE_CLE:-$HOME/.android/debug.keystore}"
export CARGO_APK_RELEASE_KEYSTORE_PASSWORD="${EPICUBE_CLE_PASSE:-android}"

cd android
cargo apk build "$@"
find ../target -name "epicube-craft-android.apk" -newer assets/donnees.zip | head -3

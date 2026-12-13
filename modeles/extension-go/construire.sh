#!/bin/sh
# Construit extension.wasm à partir de main.go. Il faut Go 1.24 ou plus : https://go.dev/dl/
set -e
cd "$(dirname "$0")"
# La première fois, Go télécharge le kit d'Epicube Craft.
[ -f go.sum ] || go mod tidy
GOOS=wasip1 GOARCH=wasm go build -buildmode=c-shared -trimpath -ldflags="-s -w" -o extension.wasm .
echo "extension.wasm est prêt."

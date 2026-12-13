@echo off
rem Construit extension.wasm a partir de main.go. Il faut Go 1.24 ou plus : https://go.dev/dl/
cd /d "%~dp0"
rem La premiere fois, Go telecharge le kit d'Epicube Craft.
if not exist go.sum go mod tidy
set GOOS=wasip1
set GOARCH=wasm
go build -buildmode=c-shared -trimpath -ldflags="-s -w" -o extension.wasm . || exit /b 1
echo extension.wasm est pret.

# Compile Epicube Craft et rassemble une version prete a distribuer pour Windows.
# Resultat : dist\epicube-craft-windows-x86_64\ et l'archive .zip du meme nom.
# Il faut Rust (https://rustup.rs) et les outils de compilation C++ de Visual Studio.
$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..")

$name = "epicube-craft-windows-x86_64"
$out = Join-Path "dist" $name

cargo build --release -p client -p server
if ($LASTEXITCODE -ne 0) { throw "La compilation a echoue." }
# Un Windows neuf n'a pas le runtime Visual C++ : les executables ne doivent pas en dependre.
foreach ($exe in "target\release\epicube-craft.exe", "target\release\epicube-craft-server.exe") {
    if (Select-String -Path $exe -Pattern "VCRUNTIME140" -SimpleMatch -Quiet) { throw "$exe depend de VCRUNTIME140.dll" }
}

if (Test-Path $out) { Remove-Item -Recurse -Force $out }
New-Item -ItemType Directory -Force $out | Out-Null
Copy-Item "target\release\epicube-craft.exe", "target\release\epicube-craft-server.exe" $out
Copy-Item -Recurse "audio" (Join-Path $out "audio")
# Les modes de jeu livres avec le jeu (UHC, Bed Wars...) et les extensions du jeu (boussole, mini-carte...), avec
# leurs sources Go ; les modeles pour ecrire mods, plugins, extensions et packs de ressources.
Copy-Item -Recurse "modes" (Join-Path $out "modes")
Copy-Item -Recurse "extensions-du-jeu" (Join-Path $out "extensions-du-jeu")
Copy-Item -Recurse "modeles" (Join-Path $out "modeles") -Exclude "target", "Cargo.lock"
@"
Epicube Craft

Lancer le jeu : double-cliquer sur epicube-craft.exe.

Serveur dedie (facultatif), dans un terminal :
    epicube-craft-server.exe --port 25600 --world monde

Les dossiers audio, modes et extensions-du-jeu doivent rester a cote de l'executable.
Pour modifier le jeu (mods, plugins, extensions, packs de ressources), partez du dossier modeles. Les mondes sont enregistres
dans le dossier saves, les reglages dans epicube-craft.cfg.

Il faut une carte graphique compatible Vulkan ou DirectX 12, avec des pilotes a jour.
"@ | Set-Content -Encoding UTF8 (Join-Path $out "LISEZ-MOI.txt")

$zip = Join-Path "dist" "$name.zip"
if (Test-Path $zip) { Remove-Item $zip }
Compress-Archive -Path $out -DestinationPath $zip
Write-Host "Pret : $out et $zip"

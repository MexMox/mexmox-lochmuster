@echo off
rem Baut dist\mexmox-lochmuster-0.1.1.zip unter Windows (Rust, Ziel wasm32-unknown-unknown, wasm-tools)
cd /d "%~dp0"
rem Workflow-Datei an ihren Platz legen (einmalig)
if exist release.yml.txt if not exist .github\workflows mkdir .github\workflows
if exist release.yml.txt move /y release.yml.txt .github\workflows\release.yml
rem Icon frisch schreiben (sauberes SVG ohne Metadaten)
> package\icons\lochmuster.svg echo ^<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"^>^<path d="M14 8 L50 8 A6 6 0 0 1 56 14 L56 50 A6 6 0 0 1 50 56 L14 56 A6 6 0 0 1 8 50 L8 14 A6 6 0 0 1 14 8 Z" fill="none" stroke="currentColor" stroke-width="4" stroke-linejoin="round"/^>^<path d="M21 19 L43 19 A3 3 0 0 1 43 25 L21 25 A3 3 0 0 1 21 19 Z" fill="currentColor"/^>^<path d="M21 29 L43 29 A3 3 0 0 1 43 35 L21 35 A3 3 0 0 1 21 29 Z" fill="currentColor"/^>^<path d="M21 39 L43 39 A3 3 0 0 1 43 45 L21 45 A3 3 0 0 1 21 39 Z" fill="currentColor"/^>^</svg^>
cargo build --release --target wasm32-unknown-unknown || goto fehler
wasm-tools component new target\wasm32-unknown-unknown\release\mexmox_lochmuster.wasm -o package\mexmox-lochmuster.wasm || goto fehler
if not exist dist mkdir dist
if exist dist\mexmox-lochmuster-0.1.1.zip del dist\mexmox-lochmuster-0.1.1.zip
cd package
tar -a -c -f ..\dist\mexmox-lochmuster-0.1.1.zip plugin.json mexmox-lochmuster.wasm icons ATTRIBUTION.md || goto fehler
cd ..
certutil -hashfile dist\mexmox-lochmuster-0.1.1.zip SHA256
echo Fertig: dist\mexmox-lochmuster-0.1.1.zip
pause
exit /b 0
:fehler
echo FEHLER beim Bauen
pause
exit /b 1

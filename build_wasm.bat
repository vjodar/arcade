cargo build --release --target wasm32-unknown-unknown
set "root_dir=target\arcade"
set "wasm_dir=%root_dir%\target\wasm32-unknown-unknown\release"
set "assets_dir=%root_dir%\assets"
set "font_dir=%assets_dir%\font"
set "sound_dir=%assets_dir%\sound"
set "texture_dir=%assets_dir%\texture"
mkdir %root_dir%
mkdir %wasm_dir%
mkdir %assets_dir%
mkdir %font_dir%
mkdir %sound_dir%
mkdir %texture_dir%
copy "target\wasm32-unknown-unknown\release\arcade.wasm" %wasm_dir%
copy "assets\font\*" %font_dir%
copy "assets\sound\*.wav" %sound_dir%
copy "assets\texture\" %texture_dir%
copy "index.html" %root_dir%
powershell -Command "Compress-Archive -Path '%root_dir%\*' -DestinationPath '%root_dir%.zip' -Force"
rmdir /S /Q %root_dir%

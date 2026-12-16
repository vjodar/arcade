cargo build --release --target wasm32-unknown-unknown
set "root_dir=target\arcade"
set "wasm_dir=%root_dir%\target\wasm32-unknown-unknown\release"
mkdir %root_dir%
mkdir %wasm_dir%
copy "target\wasm32-unknown-unknown\release\arcade.wasm" %wasm_dir%
copy "index.html" %root_dir%
powershell -Command "Compress-Archive -Path '%root_dir%\*' -DestinationPath '%root_dir%.zip' -Force"
rmdir /S /Q %root_dir%

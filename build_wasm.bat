cargo build --release --target wasm32-unknown-unknown
set "root_dir=target\arcade"
set "wasm_dir=%root_dir%\target\wasm32-unknown-unknown\release"
mkdir %root_dir%
mkdir %wasm_dir%
copy "target\wasm32-unknown-unknown\release\arcade.wasm" %wasm_dir%
copy "index.html" %root_dir%
copy "mq_js_bundle.js" %root_dir%
tar.exe -a -c -f "%root_dir%.zip" -C %root_dir% *
rmdir /S /Q %root_dir%


# !/bin/bash
set -e

# Build the WASM release
cargo build --release --target wasm32-unknown-unknown

# Define directories
root_dir="target/arcade"
wasm_dir="$root_dir/target/wasm32-unknown-unknown/release"

# Create directories
mkdir -p "$wasm_dir"

# Copy WASM binary
cp target/wasm32-unknown-unknown/release/arcade.wasm "$wasm_dir/"

# Copy index.html and mq_js_bundle.js
cp index.html "$root_dir/"
cp mq_js_bundle.js "$root_dir/"

# Compress into ZIP archive
tar -a -c -f "${root_dir}.zip" -C "$root_dir" .

# Remove temporary build directory
rm -rf "$root_dir"

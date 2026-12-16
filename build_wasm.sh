
#!/bin/bash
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

# Copy index.html
cp index.html "$root_dir/"

# Compress into ZIP archive
(
    cd target
    zip -r arcade.zip arcade
)

# Remove temporary build directory
rm -rf "$root_dir"

echo "Build packaged successfully: target/arcade.zip"

#!/bin/bash
set -e

echo "Building debug WASM..."

# Build the WASM binary in debug mode
cargo build --target wasm32-unknown-unknown

# Create deploy directory if it doesn't exist
mkdir -p deploy

# Copy the debug WASM binary to deploy folder
cp target/wasm32-unknown-unknown/debug/my-game.wasm deploy/

# copy static assets
cp -r static/* deploy/

# make a wat readable format
# wat2wasm ./deploy/my-game.wasm 

echo "Debug WASM copied to deploy/my-game.wasm"
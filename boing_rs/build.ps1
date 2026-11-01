$ErrorActionPreference = "Stop"

Write-Host "Building debug WASM..."

# Delete deploy directory if it exists
if (Test-Path "deploy") {
    Remove-Item "deploy" -Recurse -Force
}

# Build the WASM binary in debug mode
cargo build --target wasm32-unknown-unknown

# Create deploy directory if it doesn't exist
New-Item -ItemType Directory -Path "deploy" -Force | Out-Null

# Copy the debug WASM binary to deploy folder
Copy-Item -Path "target/wasm32-unknown-unknown/debug/my-game.wasm" -Destination "deploy/" -Force

# Copy static assets
Copy-Item -Path "static/*" -Destination "deploy/" -Recurse -Force

# Make a WAT readable format (optional)
# wat2wasm ./deploy/my-game.wasm

Write-Host "Debug WASM copied to deploy/my-game.wasm"

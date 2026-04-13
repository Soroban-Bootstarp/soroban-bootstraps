#!/usr/bin/env bash
# build.sh — Compile all contracts to wasm32-unknown-unknown
set -euo pipefail

TARGET="wasm32-unknown-unknown"
CONTRACTS=("token" "nft" "voting")

echo "🔨 Building contracts..."

for contract in "${CONTRACTS[@]}"; do
    echo "  → Building $contract"
    cargo build \
        --manifest-path "contracts/$contract/Cargo.toml" \
        --target "$TARGET" \
        --release \
        --quiet
done

echo "✅ All contracts built. Artifacts in target/wasm32-unknown-unknown/release/"

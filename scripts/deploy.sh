#!/usr/bin/env bash
# deploy.sh — Deploy a contract to Stellar testnet
#
# Usage: ./scripts/deploy.sh <network> <contract>
# Example: ./scripts/deploy.sh testnet token
set -euo pipefail

NETWORK="${1:-testnet}"
CONTRACT="${2:-token}"

if [[ -z "${STELLAR_SECRET_KEY:-}" ]]; then
    echo "❌ STELLAR_SECRET_KEY is not set. Copy .env.example to .env and fill it in."
    exit 1
fi

WASM="target/wasm32-unknown-unknown/release/${CONTRACT}.wasm"

if [[ ! -f "$WASM" ]]; then
    echo "❌ WASM not found at $WASM. Run ./scripts/build.sh first."
    exit 1
fi

echo "🚀 Deploying $CONTRACT to $NETWORK..."

stellar contract deploy \
    --wasm "$WASM" \
    --source "$STELLAR_SECRET_KEY" \
    --network "$NETWORK"

echo "✅ Deployment complete."

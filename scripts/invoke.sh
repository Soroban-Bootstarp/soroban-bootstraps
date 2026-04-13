#!/usr/bin/env bash
# invoke.sh — Interact with deployed contracts via Stellar CLI
#
# Usage: ./scripts/invoke.sh <contract_id> <function> [args...]
# Examples:
#   ./scripts/invoke.sh CXXX... balance --addr GABC...
#   ./scripts/invoke.sh CXXX... mint --to GABC... --amount 1000
#   ./scripts/invoke.sh CXXX... owner_of --token_id 1
set -euo pipefail

CONTRACT_ID="${1:-}"
FUNCTION="${2:-}"

if [[ -z "$CONTRACT_ID" || -z "$FUNCTION" ]]; then
    echo "Usage: ./scripts/invoke.sh <contract_id> <function> [args...]"
    exit 1
fi

shift 2  # remaining args passed through to stellar

stellar contract invoke \
    --id "$CONTRACT_ID" \
    --network "${STELLAR_NETWORK:-testnet}" \
    --source "${STELLAR_SECRET_KEY}" \
    -- "$FUNCTION" "$@"

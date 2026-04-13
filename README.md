# Soroban Bootstrap

A minimal, production-quality starter kit for building smart contracts on [Stellar Soroban](https://soroban.stellar.org) using Rust.

[![CI](https://github.com/your-org/soroban-bootstrap/actions/workflows/ci.yml/badge.svg)](https://github.com/your-org/soroban-bootstrap/actions/workflows/ci.yml)

---

## What's included

- 3 example contracts: **Token**, **NFT**, **Voting**
- Unit tests for every contract
- Shell scripts for build, deploy, and invoke
- GitHub Actions CI (build, test, fmt, clippy)
- Clean project structure ready to extend

---

## Project Structure

```
soroban-bootstrap/
├── contracts/
│   ├── token/       # Fungible token (mint, transfer, balance)
│   ├── nft/         # NFT (mint, transfer, owner_of)
│   └── voting/      # Voting (create_proposal, vote, get_votes)
├── scripts/
│   ├── build.sh     # Compile contracts to WASM
│   ├── deploy.sh    # Deploy to Stellar testnet
│   └── invoke.sh    # Call contract functions
├── docs/
│   ├── getting-started.md
│   └── contract-overview.md
├── .github/workflows/ci.yml
├── .env.example
└── Cargo.toml
```

---

## Prerequisites

- [Rust](https://rustup.rs) ≥ 1.75
- [Stellar CLI](https://developers.stellar.org/docs/tools/developer-tools/cli/stellar-cli) ≥ 21

```bash
rustup target add wasm32-unknown-unknown
cargo install --locked stellar-cli --features opt
```

---

## Quick Start

```bash
# 1. Clone
git clone https://github.com/your-org/soroban-bootstrap.git
cd soroban-bootstrap

# 2. Build contracts
./scripts/build.sh

# 3. Run tests
cargo test
```

---

## Deploy

```bash
cp .env.example .env
# Set STELLAR_SECRET_KEY in .env

source .env
./scripts/deploy.sh testnet token
# → prints CONTRACT_ID
```

---

## Invoke

```bash
source .env

# Check balance
./scripts/invoke.sh <CONTRACT_ID> balance --addr <ADDRESS>

# Mint tokens
./scripts/invoke.sh <CONTRACT_ID> mint --to <ADDRESS> --amount 1000

# Transfer tokens
./scripts/invoke.sh <CONTRACT_ID> transfer --from <FROM> --to <TO> --amount 100
```

---

## Contracts

See [docs/contract-overview.md](docs/contract-overview.md) for the full function reference.

| Contract | Functions |
|----------|-----------|
| Token | `mint`, `transfer`, `balance` |
| NFT | `mint`, `transfer`, `owner_of` |
| Voting | `create_proposal`, `vote`, `get_votes` |

---

## CI

GitHub Actions runs on every push and pull request:

- `cargo fmt --check`
- `cargo build`
- `cargo test`
- `cargo clippy`

---

## Docs

- [Getting Started](docs/getting-started.md)
- [Contract Overview](docs/contract-overview.md)

---

## License

MIT

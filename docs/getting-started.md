# Getting Started

## Prerequisites

| Tool | Version |
|------|---------|
| Rust | ≥ 1.75 |
| Stellar CLI | ≥ 21 |

## Install Rust

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
rustup target add wasm32-unknown-unknown
```

## Install Stellar CLI

```bash
cargo install --locked stellar-cli --features opt
```

## Clone & Build

```bash
git clone https://github.com/your-org/soroban-bootstrap.git
cd soroban-bootstrap
./scripts/build.sh
```

## Run Tests

```bash
cargo test
```

## Configure Environment

```bash
cp .env.example .env
# Edit .env and set STELLAR_SECRET_KEY
```

## Deploy to Testnet

```bash
source .env
./scripts/deploy.sh testnet token
```

The command prints the deployed contract ID. Save it for use with `invoke.sh`.

## Invoke a Contract

```bash
source .env
./scripts/invoke.sh <CONTRACT_ID> balance --addr <YOUR_ADDRESS>
```

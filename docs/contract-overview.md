# Contract Overview

## Token (`contracts/token`)

A minimal fungible token.

| Function | Description |
|----------|-------------|
| `mint(to, amount)` | Mint tokens to an address |
| `transfer(from, to, amount)` | Transfer tokens between addresses |
| `balance(addr)` | Query token balance |

`transfer` requires authorization from `from` via `require_auth()`.

---

## NFT (`contracts/nft`)

A minimal non-fungible token using integer IDs.

| Function | Description |
|----------|-------------|
| `mint(to, token_id)` | Mint a new NFT to an address |
| `transfer(from, to, token_id)` | Transfer NFT ownership |
| `owner_of(token_id)` | Query the current owner |

Each `token_id` is unique. Minting an existing ID panics.

---

## Voting (`contracts/voting`)

A simple on-chain proposal and voting system.

| Function | Description |
|----------|-------------|
| `create_proposal(title)` | Create a proposal, returns its ID |
| `vote(voter, proposal_id, approve)` | Cast a yes/no vote |
| `get_votes(proposal_id)` | Returns `(yes_count, no_count)` |

`vote` requires authorization from `voter`.

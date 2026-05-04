# MaeCha 🛡️💸

> **Trustless USDC escrow for freelancers — built on Stellar / Soroban**

---

## Problem

A freelance video editor in Cebu City, Philippines completes projects for
overseas clients but sometimes does not get paid or experiences long payment
delays, forcing them to lose income and avoid higher-paying clients.

## Solution

MaeCha uses Stellar where a client deposits USDC into a Soroban smart
contract, the freelancer submits work, and payment is released instantly upon
approval — ensuring trustless and guaranteed payment without intermediaries.

---

## MVP Transaction Flow (demo-able in < 2 minutes)

```
Client deposits 20 USDC
  → Soroban contract locks funds  (create_job)
    → Freelancer submits work     (submit_work)
      → Client approves           (approve_work)
        → Contract releases payment instantly to freelancer wallet ✅
```

---

## Stellar Features Used

| Feature | How MaeCha uses it |
|---|---|
| **USDC transfers** | Locked into and released from the escrow contract |
| **Soroban smart contracts** | Enforces the trustless payment lifecycle on-chain |
| **Trustlines** | Freelancer wallet must have a USDC trustline to receive payment |

---

## Contract Functions

| Function | Caller | Description |
|---|---|---|
| `create_job` | Client | Deposits USDC; creates escrow job |
| `submit_work` | Freelancer | Marks deliverable as ready |
| `approve_work` | Client | Releases payment to freelancer |
| `cancel_job` | Client | Refunds client if work not yet submitted |
| `raise_dispute` | Client | Freezes funds for manual resolution |
| `get_job` | Anyone | Read-only view of job state |

---

## Job Lifecycle

```
create_job → [Funded]
               ↓ submit_work
         [WorkSubmitted]
               ↓ approve_work          ↓ raise_dispute
          [Completed] ✅           [Disputed] ⚠️
               
[Funded] → cancel_job → [Cancelled] ↩️
```

---

## Vision & Purpose

Millions of freelancers across Southeast Asia, Africa, and Latin America
are locked out of high-paying overseas work because clients can ghost them
after delivery. MaeCha turns every gig into a binding, on-chain agreement
that neither party can manipulate — no bank, no middleman, no waiting.

---

## Prerequisites

- [Rust](https://www.rust-lang.org/tools/install) (stable, latest)
- [Soroban CLI](https://soroban.stellar.org/docs/getting-started/setup) v21+
- [stellar-cli](https://developers.stellar.org/docs/tools/developer-tools/cli/install-cli) (same binary post rebrand)

```bash
# Install / update Soroban CLI
cargo install --locked stellar-cli --features opt
```

---

## Build

```bash
# Compile to Wasm (output: target/wasm32-unknown-unknown/release/maecha.wasm)
stellar contract build
```

---

## Test

```bash
# Run all 5 unit tests
cargo test

# Run with output (useful for debugging log! macros)
cargo test -- --nocapture
```

---

## Deploy to Testnet

```bash
# 1. Generate a testnet identity (skip if you already have one)
stellar keys generate --global alice --network testnet

# 2. Fund it via Friendbot
stellar keys fund alice --network testnet

# 3. Deploy the contract
stellar contract deploy \
  --wasm target/wasm32-unknown-unknown/release/maecha.wasm \
  --source alice \
  --network testnet
# → Returns a CONTRACT_ID, e.g. CXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXX
```

---

## Sample CLI Invocations

Replace `<CONTRACT_ID>`, `<ALICE_ADDRESS>`, `<BOB_ADDRESS>`, and
`<TOKEN_ADDRESS>` with real values from your testnet deployment.

### Step 1 — Client creates job and locks 20 USDC

```bash
stellar contract invoke \
  --id <CONTRACT_ID> \
  --source alice \
  --network testnet \
  -- \
  create_job \
  --client <ALICE_ADDRESS> \
  --freelancer <BOB_ADDRESS> \
  --token <TOKEN_ADDRESS> \
  --amount 20
```

### Step 2 — Freelancer submits work

```bash
stellar contract invoke \
  --id <CONTRACT_ID> \
  --source bob \
  --network testnet \
  -- \
  submit_work \
  --freelancer <BOB_ADDRESS> \
  --job_id 1
```

### Step 3 — Client approves and payment releases instantly

```bash
stellar contract invoke \
  --id <CONTRACT_ID> \
  --source alice \
  --network testnet \
  -- \
  approve_work \
  --client <ALICE_ADDRESS> \
  --job_id 1
```

### Check job state at any time

```bash
stellar contract invoke \
  --id <CONTRACT_ID> \
  --network testnet \
  -- \
  get_job \
  --job_id 1
```

---

## Project Structure

```
maecha/
├── Cargo.toml
├── README.md
└── src/
    ├── lib.rs      ← Soroban smart contract
    └── test.rs     ← 5 unit tests
```

---

## Why This Wins

MaeCha targets a genuine, measurable pain point for 1.5 M+ Filipino
freelancers, uses Stellar's native USDC and Soroban's atomic execution
for a flow that is impossible to replicate trustlessly on traditional
payment rails, and the entire MVP is demo-able in under two minutes.

---

## License

MIT © 2025 MaeCha Contributors

## Contract

# MaeCha 🛡️💸

> **Trustless USDC escrow for freelancers — built on Stellar / Soroban**

---

## Problem

A freelance video editor in Cebu City, Philippines completes projects for
overseas clients but sometimes does not get paid or experiences long payment
delays, forcing them to lose income and avoid higher-paying clients.

## Solution

MaeCha uses Stellar where a client deposits USDC into a Soroban smart
contract, the freelancer submits work, and payment is released instantly upon
approval — ensuring trustless and guaranteed payment without intermediaries.

---

## MVP Transaction Flow (demo-able in < 2 minutes)

```
Client deposits 20 USDC
  → Soroban contract locks funds  (create_job)
    → Freelancer submits work     (submit_work)
      → Client approves           (approve_work)
        → Contract releases payment instantly to freelancer wallet ✅
```

---

## Stellar Features Used

| Feature | How MaeCha uses it |
|---|---|
| **USDC transfers** | Locked into and released from the escrow contract |
| **Soroban smart contracts** | Enforces the trustless payment lifecycle on-chain |
| **Trustlines** | Freelancer wallet must have a USDC trustline to receive payment |

---

## Contract Functions

| Function | Caller | Description |
|---|---|---|
| `create_job` | Client | Deposits USDC; creates escrow job |
| `submit_work` | Freelancer | Marks deliverable as ready |
| `approve_work` | Client | Releases payment to freelancer |
| `cancel_job` | Client | Refunds client if work not yet submitted |
| `raise_dispute` | Client | Freezes funds for manual resolution |
| `get_job` | Anyone | Read-only view of job state |

---

## Job Lifecycle

```
create_job → [Funded]
               ↓ submit_work
         [WorkSubmitted]
               ↓ approve_work          ↓ raise_dispute
          [Completed] ✅           [Disputed] ⚠️
               
[Funded] → cancel_job → [Cancelled] ↩️
```

---

## Vision & Purpose

Millions of freelancers across Southeast Asia, Africa, and Latin America
are locked out of high-paying overseas work because clients can ghost them
after delivery. MaeCha turns every gig into a binding, on-chain agreement
that neither party can manipulate — no bank, no middleman, no waiting.

---

## Prerequisites

- [Rust](https://www.rust-lang.org/tools/install) (stable, latest)
- [Soroban CLI](https://soroban.stellar.org/docs/getting-started/setup) v21+
- [stellar-cli](https://developers.stellar.org/docs/tools/developer-tools/cli/install-cli) (same binary post rebrand)

```bash
# Install / update Soroban CLI
cargo install --locked stellar-cli --features opt
```

---

## Build

```bash
# Compile to Wasm (output: target/wasm32-unknown-unknown/release/maecha.wasm)
stellar contract build
```

---

## Test

```bash
# Run all 5 unit tests
cargo test

# Run with output (useful for debugging log! macros)
cargo test -- --nocapture
```

---

## Deploy to Testnet

```bash
# 1. Generate a testnet identity (skip if you already have one)
stellar keys generate --global alice --network testnet

# 2. Fund it via Friendbot
stellar keys fund alice --network testnet

# 3. Deploy the contract
stellar contract deploy \
  --wasm target/wasm32-unknown-unknown/release/maecha.wasm \
  --source alice \
  --network testnet
# → Returns a CONTRACT_ID, e.g. CXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXX
```

---

## Sample CLI Invocations

Replace `<CONTRACT_ID>`, `<ALICE_ADDRESS>`, `<BOB_ADDRESS>`, and
`<TOKEN_ADDRESS>` with real values from your testnet deployment.

### Step 1 — Client creates job and locks 20 USDC

```bash
stellar contract invoke \
  --id <CONTRACT_ID> \
  --source alice \
  --network testnet \
  -- \
  create_job \
  --client <ALICE_ADDRESS> \
  --freelancer <BOB_ADDRESS> \
  --token <TOKEN_ADDRESS> \
  --amount 20
```

### Step 2 — Freelancer submits work

```bash
stellar contract invoke \
  --id <CONTRACT_ID> \
  --source bob \
  --network testnet \
  -- \
  submit_work \
  --freelancer <BOB_ADDRESS> \
  --job_id 1
```

### Step 3 — Client approves and payment releases instantly

```bash
stellar contract invoke \
  --id <CONTRACT_ID> \
  --source alice \
  --network testnet \
  -- \
  approve_work \
  --client <ALICE_ADDRESS> \
  --job_id 1
```

### Check job state at any time

```bash
stellar contract invoke \
  --id <CONTRACT_ID> \
  --network testnet \
  -- \
  get_job \
  --job_id 1
```

---

## Project Structure

```
maecha/
├── Cargo.toml
├── README.md
└── src/
    ├── lib.rs      ← Soroban smart contract
    └── test.rs     ← 5 unit tests
```

---

## Why This Wins

MaeCha targets a genuine, measurable pain point for 1.5 M+ Filipino
freelancers, uses Stellar's native USDC and Soroban's atomic execution
for a flow that is impossible to replicate trustlessly on traditional
payment rails, and the entire MVP is demo-able in under two minutes.

---

## License

MIT © 2025 MaeCha Contributors

##Contract

https://stellar.expert/explorer/testnet/tx/a08937bf35f7727442553f976c1c1a90cd5388d4d0542f743238211c8a13d883
https://lab.stellar.org/smart-contracts/contract-explorer?$=network$id=testnet&label=Testnet&horizonUrl=https:////horizon-testnet.stellar.org&rpcUrl=https:////soroban-testnet.stellar.org&passphrase=Test%20SDF%20Network%20/;%20September%202015;&smartContracts$explorer$contractId=CBSJOMPW5UMKT3EUH2KMX3QZMJXPWRJZ75GKOXK7EBIVMSY63HS5TEUS;;
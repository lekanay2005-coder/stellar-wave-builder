# Receiptor

**Revenue accounting for x402 payments on Stellar.**

Receiptor turns a settled x402 payment into a verifiable receipt anchored by a
Soroban contract, then feeds that receipt into an off-chain double-entry
subledger. Merchants get a tamper-evident receipt trail, settlement
reconciliation, and CSV export without putting accounting logic or token
custody on-chain.

## Why this exists

An x402 payment proves that funds settled. It does not, by itself, give an API
provider a receipt registry, revenue recognition workflow, reconciliation view,
or accounting export. Receiptor fills those gaps:

1. A facilitator settles the x402 payment.
2. The merchant backend verifies the upstream x402 signed receipt and records a
   receipt on `ReceiptLedger`.
3. The indexer consumes the contract event and the token transfer event.
4. The off-chain ledger marks the payment as receipted, receipt-only, or
   settlement-only.
5. The dashboard exposes the result and exports accounting rows as CSV.

## Repository layout

This workspace contains two deliberately separate repositories:

```text
.
├── receiptor-contract/       # Pure Rust Soroban workspace
│   └── contracts/
│       └── receipt-ledger/   # ReceiptLedger contract
└── receiptor-app/            # pnpm TypeScript monorepo
    ├── packages/sdk/         # Contract client, x402 parsing, ledger, CSV
    ├── apps/web/             # Next.js merchant dashboard
    └── indexer/              # RPC poller, Postgres schema, REST API
```

The contract is a leaf: it imports only `soroban-sdk`, makes no cross-contract
calls, and does not transfer or custody tokens. The app repository consumes its
three public functions:

- `record_receipt(payee, payer, asset, amount, service_id, nonce)`
- `get_receipt(receipt_hash)`
- `receipt_count()`

## Architecture

```text
                         ┌──────────────────────────┐
                         │        Soroban RPC        │
                         │ ReceiptLedger + transfers │
                         └────────────┬─────────────┘
                                      │ events / reads
                                      ▼
┌──────────────┐  REST   ┌──────────────────────────┐
│ Next.js web  │◄───────►│ Indexer + REST API        │
│ dashboard    │         │ RPC poller + reconciliation│
└──────┬───────┘         └────────────┬─────────────┘
       │                              │
       │ read-only RPC                ▼
       │                    ┌───────────────────────┐
       └───────────────────►│ PostgreSQL / Drizzle  │
                            │ receipts, settlements,│
                            │ ledger entries, cursor│
                            └───────────────────────┘

Merchant backend/worker ── @receiptor/sdk ── signs record_receipt
```

## Local requirements

- Node.js 22 or newer
- pnpm 10 or newer
- Rust toolchain pinned by `receiptor-contract/rust-toolchain.toml`
- PostgreSQL 16 for the indexer
- A deployed `ReceiptLedger` contract and a funded merchant account for live
  recording

## Start the app repository

```bash
cd receiptor-app
pnpm install
cp .env.example .env.local
# Fill in the contract, RPC, database, and merchant values.

pnpm --filter @receiptor/indexer migrate
pnpm typecheck
pnpm test
pnpm build
```

Run the backend and frontend in separate terminals:

```bash
cd receiptor-app
pnpm --filter @receiptor/indexer dev
```

```bash
cd receiptor-app
pnpm --filter @receiptor/web dev
```

The dashboard runs at `http://localhost:3000`. The indexer API runs at
`http://localhost:3001` by default. The web console includes animated
Dashboard, Receipts, Settlements, Ledger, Reconciliation, Analytics, Export,
and Settings views, with real API polling rather than generated live data.

## Environment variables

Copy `.env.example` from `receiptor-app/`. The important boundaries are:

| Variable | Used by | Secret |
|---|---|---:|
| `SOROBAN_RPC_URL` | indexer/server | No |
| `NETWORK_PASSPHRASE` | server-side SDK | No |
| `RECEIPT_LEDGER_CONTRACT_ID` | indexer and server | No |
| `USDC_CONTRACT_ID` | indexer reconciliation | No |
| `START_LEDGER` | indexer cursor fallback | No |
| `POLL_INTERVAL_SECONDS` | indexer | No |
| `DATABASE_URL` | indexer | **Yes** |
| `MERCHANT_SECRET_KEY` | server-side receipt recording | **Yes** |
| `NEXT_PUBLIC_SOROBAN_RPC_URL` | browser read-only RPC | No |
| `NEXT_PUBLIC_RECEIPT_LEDGER_CONTRACT_ID` | browser dashboard | No |
| `NEXT_PUBLIC_NETWORK_PASSPHRASE` | browser dashboard | No |
| `NEXT_PUBLIC_INDEXER_API_URL` | browser dashboard | No |
| `ADMIN_USERNAME` | indexer admin login | **Yes** |
| `ADMIN_PASSWORD` | indexer admin login | **Yes** |
| `SESSION_SECRET` | signed session cookies | **Yes** |
| `WEB_ORIGIN` | indexer CORS allowlist | No |
| `COOKIE_SECURE` | HTTPS cookie mode (`true` in production) | No |

Set `ADMIN_USERNAME`, `ADMIN_PASSWORD`, and a long random `SESSION_SECRET` in the
indexer environment. The API uses an HttpOnly signed session cookie, and all
receipt, settlement, ledger, and summary routes require authentication. Never
put admin credentials in a `NEXT_PUBLIC_*` variable.

## Indexer API

The backend exposes:

- `GET /health` — health response.
- `GET /summary` — receipt, settlement, and ledger-entry totals.
- `GET /receipts` — indexed receipts.
- `GET /receipts/:hash` — one indexed receipt.
- `GET /settlements` — indexed token transfer settlements.
- `GET /ledger` — derived double-entry rows.
- `POST /receipts` — server-side receipt recording. The merchant secret stays
  inside the indexer process.

The indexer persists its ledger cursor and uses idempotent keys for receipts,
settlements, and ledger rows. Replaying an event range is safe.

## SDK example

The SDK keeps Soroban `i128` and `u64` values as `bigint`:

```ts
import { recordReceipt } from "@receiptor/sdk";

const result = await recordReceipt({
  rpcUrl: process.env.SOROBAN_RPC_URL!,
  networkPassphrase: process.env.NETWORK_PASSPHRASE!,
  contractId: process.env.RECEIPT_LEDGER_CONTRACT_ID!,
  merchantSecretKey: process.env.MERCHANT_SECRET_KEY!,
  payee: "G...",
  payer: "G...",
  asset: "C...",
  amount: 10000n,
  serviceId: "00".repeat(32),
  nonce: 1n,
});

console.log(result.txHash, result.receiptHash);
```

The SDK verifies the official x402 `offer-receipt` signature. Because that
signed artifact does not contain every field required by `ReceiptLedger`, the
facilitator settlement context is supplied separately rather than being
invented by Receiptor.

## Build and test the contract

```bash
cd receiptor-contract
make test
make fmt
make clippy
make build-wasm
```

Deploying requires the Stellar CLI, a configured source account, and a network
choice. After deployment, put the returned contract ID in
`receiptor-app/.env.local`.

## Contract safety boundaries

`ReceiptLedger` deliberately does not:

- transfer tokens;
- custody funds;
- perform double-entry accounting on-chain;
- call another contract;
- expose admin, pause, or upgrade controls.

The only write authorization is `payee.require_auth()`. The contract derives the
receipt hash from the six canonical fields and rejects non-positive amounts and
duplicate receipt hashes.

## Current verification status

The local repositories currently pass:

```text
receiptor-app:      pnpm typecheck, pnpm test, pnpm build
receiptor-contract: cargo test --workspace
```

A live end-to-end test additionally requires a deployed contract, funded testnet
accounts, a PostgreSQL instance, and populated environment variables.

# Receiptor — Contracts

Soroban contract for Receiptor: verifiable receipts for x402 payments on Stellar.

## `ReceiptLedger`

Anchors a tamper-evident, timestamped receipt for each settled x402 payment.
No money is handled here — the payment is settled by the x402 facilitator; this
contract only records a verifiable receipt.

- `record_receipt(payee, payer, asset, amount, service_id, nonce) -> hash`
  — requires `payee` auth; returns the canonical receipt hash.
- `get_receipt(hash) -> Receipt | null`
- `receipt_count() -> u64`

## Build & test

```bash
rustup target add wasm32v1-none
make build-wasm
make test
make clippy
```

## Deploy (testnet)

```bash
stellar contract deploy \
  --wasm target/wasm32v1-none/release/receipt_ledger.wasm \
  --source <name> --network testnet
```

Record the returned contract ID here and in `receiptor-app`'s `.env.local`.

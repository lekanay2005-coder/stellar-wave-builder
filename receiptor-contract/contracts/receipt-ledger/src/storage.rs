use soroban_sdk::{contractevent, contracttype, symbol_short, Address, BytesN, Symbol};

/// Persistent storage key for the running receipt counter.
pub(crate) const TOTAL_KEY: Symbol = symbol_short!("total");

/// A recorded x402 payment receipt.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Receipt {
    pub payer: Address,
    pub payee: Address,
    pub asset: Address, // SAC token contract address, e.g. USDC
    pub amount: i128,   // raw token units (USDC has 7 decimals)
    pub service_id: BytesN<32>,
    pub nonce: u64,
    pub ts: u64,
}

/// Emitted on every successful `record_receipt`.
#[contractevent]
pub struct ReceiptRecorded {
    pub receipt_hash: BytesN<32>,
    pub payer: Address,
    pub payee: Address,
    pub asset: Address,
    pub amount: i128,
    pub service_id: BytesN<32>,
    pub nonce: u64,
    pub ts: u64,
}

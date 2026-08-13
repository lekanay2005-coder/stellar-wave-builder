use soroban_sdk::xdr::ToXdr;
use soroban_sdk::{contract, contractimpl, Address, BytesN, Env, IntoVal, Val, Vec};

use crate::error::Error;
use crate::storage::{Receipt, ReceiptRecorded, TOTAL_KEY};

#[contract]
pub struct ReceiptLedger;

#[contractimpl]
impl ReceiptLedger {
    /// Anchor a receipt for a settled x402 payment.
    ///
    /// `payee` is the merchant; it must authorize the call, so only the
    /// seller can receipt their own payment. The canonical receipt hash is
    /// derived in-contract and returned.
    pub fn record_receipt(
        env: Env,
        payee: Address,
        payer: Address,
        asset: Address,
        amount: i128,
        service_id: BytesN<32>,
        nonce: u64,
    ) -> Result<BytesN<32>, Error> {
        payee.require_auth();

        if amount <= 0 {
            return Err(Error::InvalidAmount);
        }

        let receipt_hash =
            Self::hash(&env, &payer, &payee, &asset, amount, &service_id, nonce);

        if env
            .storage()
            .persistent()
            .get::<_, Receipt>(&receipt_hash)
            .is_some()
        {
            return Err(Error::ReceiptExists);
        }

        let ts = env.ledger().timestamp();
        let receipt = Receipt {
            payer,
            payee: payee.clone(),
            asset,
            amount,
            service_id: service_id.clone(),
            nonce,
            ts,
        };
        env.storage().persistent().set(&receipt_hash, &receipt);

        let total = env
            .storage()
            .persistent()
            .get::<_, u64>(&TOTAL_KEY)
            .unwrap_or(0);
        env.storage().persistent().set(&TOTAL_KEY, &(total + 1));

        let event = ReceiptRecorded {
            receipt_hash: receipt_hash.clone(),
            payer: receipt.payer.clone(),
            payee,
            asset: receipt.asset.clone(),
            amount,
            service_id,
            nonce,
            ts,
        };
        env.events().publish_event(&event);

        Ok(receipt_hash)
    }

    /// Read a receipt by its canonical hash.
    pub fn get_receipt(env: Env, receipt_hash: BytesN<32>) -> Option<Receipt> {
        env.storage().persistent().get(&receipt_hash)
    }

    /// Total number of recorded receipts.
    pub fn receipt_count(env: Env) -> u64 {
        env.storage()
            .persistent()
            .get::<_, u64>(&TOTAL_KEY)
            .unwrap_or(0)
    }

    /// Canonical receipt hash: sha256 over the XDR encoding of a `Vec<Val>`
    /// holding the six fields in fixed order. Never trust a caller-supplied
    /// hash.
    fn hash(
        env: &Env,
        payer: &Address,
        payee: &Address,
        asset: &Address,
        amount: i128,
        service_id: &BytesN<32>,
        nonce: u64,
    ) -> BytesN<32> {
        let packed: Vec<Val> = Vec::from_array(env, [
            payer.clone().into_val(env),
            payee.clone().into_val(env),
            asset.clone().into_val(env),
            amount.into_val(env),
            service_id.clone().into_val(env),
            nonce.into_val(env),
        ]);
        let bytes = packed.to_xdr(env);
        env.crypto().sha256(&bytes).into()
    }
}

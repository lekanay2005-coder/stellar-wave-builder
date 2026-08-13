use soroban_sdk::testutils::Address as _;
use soroban_sdk::{Address, BytesN, Env};

use crate::contract::{ReceiptLedger, ReceiptLedgerClient};
use crate::error::Error;

fn setup() -> (Env, Address, Address, Address, Address, BytesN<32>) {
    let env = Env::default();
    let contract_id = env.register(ReceiptLedger, ());
    let payee = Address::generate(&env);
    let payer = Address::generate(&env);
    let asset = Address::generate(&env);
    let service_id = BytesN::<32>::from_array(&env, &[7u8; 32]);
    (env, contract_id, payee, payer, asset, service_id)
}

#[test]
fn record_and_get() {
    let (env, contract_id, payee, payer, asset, service_id) = setup();
    env.mock_all_auths();
    let client = ReceiptLedgerClient::new(&env, &contract_id);

    let amount: i128 = 1_000_000;
    let nonce: u64 = 1;

    let hash = client.record_receipt(&payee, &payer, &asset, &amount, &service_id, &nonce);

    // payee.require_auth() was requested for the merchant, and only for them.
    // (Check immediately: auths() reflects only the most recent invocation.)
    let auths = env.auths();
    assert_eq!(auths.len(), 1);
    assert_eq!(auths[0].0, payee);

    let receipt = client.get_receipt(&hash).expect("receipt must exist");
    assert_eq!(receipt.payer, payer);
    assert_eq!(receipt.payee, payee);
    assert_eq!(receipt.asset, asset);
    assert_eq!(receipt.amount, amount);
    assert_eq!(receipt.service_id, service_id);
    assert_eq!(receipt.nonce, nonce);
    assert_eq!(client.receipt_count(), 1);
}

#[test]
fn deterministic_and_duplicate_rejected() {
    let (env, contract_id, payee, payer, asset, service_id) = setup();
    env.mock_all_auths();
    let client = ReceiptLedgerClient::new(&env, &contract_id);

    let amount: i128 = 100;
    let nonce: u64 = 2;

    let first =
        client.record_receipt(&payee, &payer, &asset, &amount, &service_id, &nonce);

    // Same six fields -> same hash -> ReceiptExists.
    let dup =
        client.try_record_receipt(&payee, &payer, &asset, &amount, &service_id, &nonce);
    assert!(matches!(dup, Err(Ok(Error::ReceiptExists))));

    // Different nonce -> different hash.
    let other =
        client.record_receipt(&payee, &payer, &asset, &amount, &service_id, &3);
    assert_ne!(first, other);
    assert_eq!(client.receipt_count(), 2);
}

#[test]
fn invalid_amount_rejected() {
    let (env, contract_id, payee, payer, asset, service_id) = setup();
    env.mock_all_auths();
    let client = ReceiptLedgerClient::new(&env, &contract_id);

    let res =
        client.try_record_receipt(&payee, &payer, &asset, &0, &service_id, &1);
    assert!(matches!(res, Err(Ok(Error::InvalidAmount))));
}

#[test]
fn unauthorized_payee_rejected() {
    let (env, contract_id, payee, payer, asset, service_id) = setup();
    // Deliberately no mock_all_auths: the payee has not authorized.
    let client = ReceiptLedgerClient::new(&env, &contract_id);

    let res = client.try_record_receipt(&payee, &payer, &asset, &100, &service_id, &1);
    assert!(matches!(res, Err(Err(_))));
}

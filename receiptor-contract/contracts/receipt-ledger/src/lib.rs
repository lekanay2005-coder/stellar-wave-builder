#![no_std]

mod contract;
mod error;
mod storage;

#[cfg(test)]
mod test;

pub use crate::contract::ReceiptLedger;
pub use crate::error::Error;
pub use crate::storage::{Receipt, ReceiptRecorded};

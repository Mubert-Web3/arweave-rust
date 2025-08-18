#![cfg_attr(not(feature = "std"), no_std)]

#[cfg(feature = "std")]
pub mod extension;
#[cfg(feature = "std")]
pub mod signer;

pub const MAX_TX_DATA: u64 = 10_000_000;

extern crate alloc;
extern crate core;

use alloc::{string::String, sync::Arc, vec::Vec};
use scale_codec::{Decode, Encode};

#[derive(Debug, Decode, Encode)]
pub struct Transaction {
    pub tx: String,
    pub id: String,
    pub reward: u64,
}

#[derive(Debug, Decode, Encode)]
pub enum Error {
    CannotCreateTx(String),
    CannotSignTx(String),
    CannotSerializeTx(String),
    DataTooBig(String, u64, u64),
}

pub trait ArweaveSigner: Send + Sync {
    fn enabled(&self) -> bool {
        false
    }
    fn signed_transaction(
        &self,
        data: Vec<u8>,
        fee: u64,
        last_tx: &str,
        tags: Vec<(Vec<u8>, Vec<u8>)>,
    ) -> Result<Transaction, Error>;

    fn toggle_enable(&self);
}

impl<T: ArweaveSigner + ?Sized> ArweaveSigner for Arc<T> {
    fn enabled(&self) -> bool {
        (**self).enabled()
    }
    fn signed_transaction(
        &self,
        data: Vec<u8>,
        fee: u64,
        last_tx: &str,
        tags: Vec<(Vec<u8>, Vec<u8>)>,
    ) -> Result<Transaction, Error> {
        (**self).signed_transaction(data, fee, last_tx, tags)
    }

    fn toggle_enable(&self) {
        (**self).toggle_enable()
    }
}

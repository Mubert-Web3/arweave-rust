#![cfg_attr(not(feature = "std"), no_std)]
extern crate alloc;

use alloc::vec::Vec;

#[cfg(feature = "std")]
use sp_externalities::ExternalitiesExt;

#[cfg(feature = "std")]
use ar_substrate::extension::ArweaveSignerExt;

use ar_substrate::{Error, Transaction};

#[sp_runtime_interface::runtime_interface]
pub trait ArweaveExtension {
    fn signed_transaction(
        &mut self,
        data: Vec<u8>,
        fee: u64,
        last_tx: &str,
        tags: Vec<(Vec<u8>, Vec<u8>)>,
    ) -> Result<Transaction, Error> {
        self.extension::<ArweaveSignerExt>()
            .expect("")
            .signed_transaction(data, fee, last_tx, tags)
    }

    fn enabled(&mut self) -> bool {
        match self.extension::<ArweaveSignerExt>() {
            Some(v) => v.enabled(),
            None => false,
        }
    }
}

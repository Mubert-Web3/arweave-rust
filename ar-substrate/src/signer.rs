use crate::{ArweaveSigner, Error, Transaction, MAX_TX_DATA};
use alloc::boxed::Box;
use alloc::vec;
use alloc::vec::Vec;
use ar_core::base64::Base64;
use ar_core::sign::{RSASigner, Wallet};
use ar_core::tags::Tag;
use ar_core::Tx;
use core::str::FromStr;
use std::sync::Mutex;

pub struct ArweaveExtensionImpl {
    pub signer: RSASigner,
    pub enabled: Mutex<bool>,
}

impl ArweaveSigner for ArweaveExtensionImpl {
    fn enabled(&self) -> bool {
        if let Ok(e) = self.enabled.lock() {
            return *e;
        };
        false
    }

    fn signed_transaction(
        &self,
        data: Vec<u8>,
        fee: u64,
        last_tx: &str,
        tags: Vec<(Vec<u8>, Vec<u8>)>,
    ) -> Result<Transaction, Error> {
        let mut tags_list = vec![];

        for (name, value) in tags {
            tags_list.push(Tag::<Base64> {
                name: Base64(name),
                value: Base64(value),
            })
        }

        let transaction = Tx::new(
            self.signer.public_key(),
            Base64::empty(),
            data,
            fee,
            Base64::from_str(last_tx).unwrap(),
            tags_list,
        )
        .map_err(|e| Error::CannotCreateTx(e.to_string()))?;

        let signed_transaction = transaction
            .sign(Box::new(self.signer.clone()))
            .map_err(|e| Error::CannotSignTx(e.to_string()))?;

        if signed_transaction.data.0.len() > MAX_TX_DATA as usize {
            Err(Error::DataTooBig(
                "data is too big".to_string(),
                MAX_TX_DATA,
                signed_transaction.data.0.len() as u64,
            ))
        } else {
            let tx = serde_json::to_string(&signed_transaction)
                .map_err(|e| Error::CannotSerializeTx(e.to_string()))?;
            Ok(Transaction {
                tx,
                id: signed_transaction.id.to_string(),
                reward: signed_transaction.reward,
            })
        }
    }

    fn toggle_enable(&self) {
        if let Ok(mut enabled) = self.enabled.lock() {
            *enabled = !*enabled;
        }
    }
}

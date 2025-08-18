use crate::tx_client::TxClient;
use crate::upload::Uploader;

use futures::StreamExt;
use futures::{stream, Stream};
use pretend::StatusCode;
use reqwest::Client;
use serde::{Deserialize, Serialize};

use ar_core::base64::Base64;
use ar_core::types::TxStatus;
use ar_core::Tx;

use ar_errors::*;

pub mod client;
pub mod network;
pub mod tx_client;
pub mod upload;
pub mod wallet;

#[derive(Debug, Serialize, Deserialize)]
pub struct OraclePrice {
    pub arweave: OraclePricePair,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct OraclePricePair {
    pub usd: f32,
}

pub struct Arweave {
    pub base_url: url::Url,
    tx_client: TxClient,
    uploader: Uploader,
}
impl Arweave {
    pub fn from_keypair_path(base_url: url::Url) -> Result<Arweave> {
        let tx_client = TxClient::new(reqwest::Client::new(), base_url.clone())?;
        let uploader = Uploader::new(base_url.clone());
        let arweave = Arweave {
            base_url,
            tx_client,
            uploader,
        };
        Ok(arweave)
    }

    pub async fn post_transaction(&self, signed_transaction: &Tx) -> Result<(String, u64)> {
        self.tx_client
            .post_transaction(signed_transaction)
            .await
            .map(|(id, reward)| (id.to_string(), reward))
    }

    pub async fn get_last_tx(&self) -> Result<Base64> {
        self.tx_client.get_last_tx().await
    }

    pub async fn get_fee(&self, target: Base64, data_len: usize) -> Result<u64> {
        self.tx_client.get_fee(target, data_len).await
    }

    pub async fn get_tx(&self, id: Base64) -> Result<(StatusCode, Option<Tx>)> {
        self.tx_client.get_tx(id).await
    }

    pub async fn get_tx_status(&self, id: Base64) -> Result<(StatusCode, Option<TxStatus>)> {
        self.tx_client.get_tx_status(id).await
    }

    pub async fn post_transaction_chunks(
        &self,
        signed_transaction: Tx,
        chunks_buffer: usize,
    ) -> Result<(String, u64)> {
        if signed_transaction.id.0.is_empty() {
            return Err(Error::UnsignedTransaction);
        }

        let transaction_with_no_data = signed_transaction.clone_with_no_data()?;
        let (id, reward) = self.post_transaction(&transaction_with_no_data).await?;

        let results: Vec<Result<usize>> =
            Self::upload_transaction_chunks_stream(self, signed_transaction, chunks_buffer)
                .collect()
                .await;

        results.into_iter().collect::<Result<Vec<usize>>>()?;

        Ok((id, reward))
    }

    fn upload_transaction_chunks_stream(
        &self,
        signed_transaction: Tx,
        buffer: usize,
    ) -> impl Stream<Item = Result<usize>> + '_ {
        let client = Client::new();
        stream::iter(0..signed_transaction.chunks.len())
            .map(move |i| {
                let chunk = signed_transaction.get_chunk(i).unwrap(); //TODO: remove this unwrap
                self.uploader.post_chunk_with_retries(chunk, client.clone())
            })
            .buffer_unordered(buffer)
    }
}

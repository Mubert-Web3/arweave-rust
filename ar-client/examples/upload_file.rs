use std::fs;
use std::path::PathBuf;
use std::str::FromStr;
use url::Url;

use ar_client::Arweave;
use ar_core::base64::Base64;
use ar_core::consts::MAX_TX_DATA;
use ar_core::sign::{RSASigner, Wallet};
use ar_core::tags::Tag;
use ar_core::Tx;

#[tokio::main]
async fn main() {
    let path = PathBuf::from_str("test_wallet.json").unwrap();
    let file_path = PathBuf::from_str("test_image.jpg").unwrap();
    let target = Base64::empty();

    let signer = RSASigner::parse_jwt_path(path).unwrap();

    let arweave =
        Arweave::from_keypair_path(Url::from_str("https://arweave.net").unwrap()).unwrap();
    let data = fs::read(file_path.clone()).expect("Could not read file");

    let fee = arweave.get_fee(target.clone(), data.len()).await.unwrap();

    let last_tx = arweave.get_last_tx().await.unwrap();

    let transaction = Tx::new(
        signer.public_key(),
        target,
        data,
        fee,
        last_tx,
        vec![Tag::<Base64> {
            name: Base64("Content-Type".into()),
            value: Base64("image/jpeg".into()),
        }],
    )
    .unwrap();
    let signed_transaction = transaction.sign(Box::new(signer)).unwrap();

    let (id, reward) = if signed_transaction.data.0.len() > MAX_TX_DATA as usize {
        println!("post_transaction_chunks");
        arweave
            .post_transaction_chunks(signed_transaction, 100)
            .await
            .unwrap()
    } else {
        println!("post_transaction");
        arweave.post_transaction(&signed_transaction).await.unwrap()
    };

    println!("{:?} {:?}", id, reward);
}

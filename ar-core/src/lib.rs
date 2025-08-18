#![cfg_attr(not(feature = "std"), no_std)]
extern crate alloc;
extern crate core;

use alloc::boxed::Box;
use alloc::string::ToString;
use alloc::vec;
use alloc::vec::Vec;
use core::fmt::Debug;

#[cfg(feature = "std")]
use jsonwebkey::JsonWebKey;

use rsa::pkcs8::DecodePublicKey;
use rsa::sha2::{Digest, Sha256};
use rsa::{Pss, RsaPublicKey};

use crate::base64::Base64;
use crate::currency::Currency;
use crate::hash::{deep_hash, sha256, DeepHashItem};
use crate::merkle::{generate_data_root, generate_leaves, resolve_proofs, Node, Proof};
use crate::sign::Signer;
use crate::tags::{Tag, ToItems};

use ar_errors::*;

pub mod base64;
pub mod consts;
pub mod currency;
pub mod hash;
pub mod merkle;
pub mod parser;
pub mod sign;
pub mod tags;
pub mod types;
pub mod utils;

#[derive(Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Deserialize))]
pub struct Tx {
    /* Fields required for signing */
    pub format: u8,
    pub id: Base64,
    pub last_tx: Base64,
    pub owner: Base64,
    pub tags: Vec<Tag<Base64>>,
    pub target: Base64,
    pub quantity: Currency,
    pub data_root: Base64,
    pub data: Base64,
    pub data_size: u64,
    pub reward: u64,
    pub signature: Base64,
    #[cfg_attr(feature = "serde", serde(skip))]
    pub chunks: Vec<Node>,
    #[cfg_attr(feature = "serde", serde(skip))]
    pub proofs: Vec<Proof>,
}

impl<'a> ToItems<'a, Tx> for Tx {
    fn to_deep_hash_item(&'a self) -> Result<DeepHashItem> {
        match &self.format {
            1 => {
                let quantity = Base64::from_utf8_str(&self.quantity.to_string()).unwrap();
                let reward = Base64::from_utf8_str(&self.reward.to_string()).unwrap();
                let mut children: Vec<DeepHashItem> = vec![
                    &self.owner,
                    &self.target,
                    &self.data,
                    &quantity,
                    &reward,
                    &self.last_tx,
                ]
                .into_iter()
                .map(|op| DeepHashItem::from_item(&op.0))
                .collect();
                children.push(self.tags.to_deep_hash_item()?);

                Ok(DeepHashItem::from_children(children))
            }
            2 => {
                let mut children: Vec<DeepHashItem> = vec![
                    self.format.to_string().as_bytes(),
                    &self.owner.0,
                    &self.target.0,
                    self.quantity.to_string().as_bytes(),
                    self.reward.to_string().as_bytes(),
                    &self.last_tx.0,
                ]
                .into_iter()
                .map(DeepHashItem::from_item)
                .collect();
                children.push(self.tags.to_deep_hash_item()?);
                children.push(DeepHashItem::from_item(
                    self.data_size.to_string().as_bytes(),
                ));
                children.push(DeepHashItem::from_item(&self.data_root.0));

                Ok(DeepHashItem::from_children(children))
            }
            _ => unreachable!(),
        }
    }
}

impl Tx {
    fn generate_merkle(data: Vec<u8>) -> Result<Tx> {
        if data.is_empty() {
            let empty = Base64(vec![]);
            Ok(Tx {
                format: 2,
                data_size: 0,
                data: empty.clone(),
                data_root: empty,
                chunks: vec![],
                proofs: vec![],
                ..Default::default()
            })
        } else {
            let mut chunks = generate_leaves(data.clone()).unwrap();
            let root = generate_data_root(chunks.clone()).unwrap();
            let data_root = Base64(root.id.into_iter().collect());
            let mut proofs = resolve_proofs(root, None).unwrap();

            // Discard the last chunk & proof if it's zero length.
            let last_chunk = chunks.last().unwrap();
            if last_chunk.max_byte_range == last_chunk.min_byte_range {
                chunks.pop();
                proofs.pop();
            }

            Ok(Tx {
                format: 2,
                data_size: data.len() as u64,
                data: Base64(data),
                data_root,
                chunks,
                proofs,
                ..Default::default()
            })
        }
    }

    pub fn sign(mut self, s: Box<dyn Signer>) -> Result<Tx> {
        let deep_hash_item = self.to_deep_hash_item()?;
        let signature_data = deep_hash(deep_hash_item);
        let signature = s.sign(&signature_data)?;
        let id = sha256(&signature.0);
        self.signature = signature;
        self.id = Base64(id.to_vec());
        Ok(self)
    }

    #[cfg(feature = "std")]
    pub fn verify(&self) -> Result<()> {
        if self.signature.is_empty() {
            return Err(Error::UnsignedTransaction);
        }

        let deep_hash_item = self.to_deep_hash_item()?;
        let message = hash::deep_hash(deep_hash_item);
        let signature = &self.signature;

        let jwt_str = self.owner.jwt_str();
        let jwk: JsonWebKey = jwt_str.parse().unwrap();

        let pub_key = RsaPublicKey::from_public_key_der(jwk.key.to_der().as_slice()).unwrap();

        let digest = rsa::sha2::Sha256::digest(message).to_vec();
        pub_key
            .verify(Pss::new::<Sha256>(), &digest, &signature.0)
            .map(|_| ())
            .map_err(Error::InvalidSignature)
    }
}

impl Tx {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        owner: Base64,
        target: Base64,
        data: Vec<u8>,
        fee: u64,
        last_tx: Base64,
        other_tags: Vec<Tag<Base64>>,
    ) -> Result<Self> {
        let mut transaction = Tx::generate_merkle(data)?;
        transaction.owner = owner;

        let mut tags = vec![];
        tags.extend(other_tags);
        transaction.tags = tags;
        transaction.last_tx = last_tx;
        transaction.reward = fee;
        transaction.quantity = Currency::from(0);
        transaction.target = target;

        Ok(transaction)
    }

    pub fn clone_with_no_data(&self) -> Result<Self> {
        Ok(Self {
            format: self.format,
            id: self.id.clone(),
            last_tx: self.last_tx.clone(),
            owner: self.owner.clone(),
            tags: self.tags.clone(),
            target: self.target.clone(),
            quantity: self.quantity,
            data_root: self.data_root.clone(),
            data: Base64::default(),
            data_size: self.data_size,
            reward: self.reward,
            signature: self.signature.clone(),
            chunks: Vec::new(),
            proofs: Vec::new(),
        })
    }

    pub fn get_chunk(&self, idx: usize) -> Result<Chunk> {
        Ok(Chunk {
            data_root: self.data_root.clone(),
            data_size: self.data_size,
            data_path: Base64(self.proofs[idx].proof.clone()),
            offset: self.proofs[idx].offset,
            chunk: Base64(
                self.data.0[self.chunks[idx].min_byte_range..self.chunks[idx].max_byte_range]
                    .to_vec(),
            ),
        })
    }
}

#[derive(Debug, Default, Eq, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Chunk {
    pub data_root: Base64,
    pub data_size: u64,
    pub data_path: Base64,
    pub offset: usize,
    pub chunk: Base64,
}

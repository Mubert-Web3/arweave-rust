use crate::base64::Base64;
use alloc::string::String;
use alloc::vec::Vec;
use serde_aux::prelude::*;

#[derive(Debug, Clone, Eq, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct BaseTag {
    pub name: Base64,
    pub value: Base64,
}

#[derive(Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct NetworkInfo {
    pub network: String,
    pub version: usize,
    pub release: usize,
    pub height: u128,
    pub current: Base64,
    pub blocks: usize,
    pub peers: usize,
    pub queue_length: usize,
    pub node_state_latency: usize,
}

#[derive(Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct ProofOfAccess {
    pub option: String,
    pub tx_path: Base64,
    pub data_path: Base64,
    pub chunk: Base64,
}

//Defined in https://docs.arweave.org/developers/server/http-api#block-format
#[derive(Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct BlockInfo {
    pub nonce: Base64,
    pub previous_block: Base64,
    pub timestamp: u64,
    pub last_retarget: u64,
    #[cfg_attr(
        feature = "serde",
        serde(deserialize_with = "deserialize_string_from_number")
    )]
    pub diff: String,
    pub height: u64,
    pub hash: Base64,
    pub indep_hash: Base64,
    pub txs: Vec<Base64>,
    pub wallet_list: Base64,
    pub reward_addr: Base64,
    pub tags: Vec<BaseTag>,
    pub reward_pool: u64,
    pub weave_size: u64,
    pub block_size: u64,

    //V2 Stuff
    pub cumulative_diff: Option<String>,
    pub hash_list_merkle: Option<Base64>,

    // V3 stuff
    pub tx_root: Base64,
    pub tx_tree: Vec<Base64>,
    pub poa: ProofOfAccess,
}
#[derive(Debug, Default, Eq, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Deserialize))]
pub struct Tx {
    pub format: u8,
    pub id: Base64,
    pub last_tx: Base64,
    pub owner: Base64,
    pub tags: Vec<BaseTag>,
    pub target: Base64,
    pub quantity: String,
    pub data_root: Base64,
    pub data: Base64,
    pub data_size: String,
    pub reward: String,
    pub signature: Base64,
}

#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct TxStatus {
    pub block_height: u128,
    pub block_indep_hash: Base64,
    pub number_of_confirmations: u64,
}

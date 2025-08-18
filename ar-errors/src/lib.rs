#![cfg_attr(not(feature = "std"), no_std)]
extern crate alloc;

use alloc::string::String;
pub type Result<T> = core::result::Result<T, Error>;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("Error getting oracle price: {0}")]
    OracleGetPriceError(String),

    #[error("Getting Arweave price from oracle: {0}")]
    GetPriceError(String),

    #[error("Status code not Ok")]
    StatusCodeNotOk,

    #[error("Unsigned transaction")]
    UnsignedTransaction,

    #[error("Invalid proof")]
    InvalidProof,

    #[error("Slice error")]
    SliceError,

    #[error("Invalid tag encoding.")]
    InvalidValueForTx,

    #[error("Invalid tag encoding.")]
    InvalidTagEncoding,

    #[error("Error getting network info: {0}")]
    NetworkInfoError(String),

    #[error("No bytes left.")]
    NoBytesLeft,

    #[error("Crypto error: {0}")]
    CryptoError(String),

    #[error("Error getting transaction info: {0}")]
    TransactionInfoError(String),

    #[error("Unknown Error.")]
    UnknownError,

    #[error("Error getting wallet: {0}")]
    WalletError(String),

    #[error("Invalid signature: {0}")]
    InvalidSignature(rsa::Error),

    #[error("Error posting chunk: {0}")]
    PostChunkError(String),

    #[error("Error signing: {0}")]
    SigningError(String),

    #[error("No field present: {0}")]
    NoneError(String), //TODO: add option::NoneError implementation when released

    #[cfg(feature = "std")]
    #[error("Io Error")]
    IoError(std::io::Error),

    #[error("ParseIntError")]
    ParseIntError(core::num::ParseIntError),

    #[cfg(feature = "std")]
    #[error("UrlParseError")]
    UrlParseError(url::ParseError),

    #[error("FromUtf8Error")]
    FromUtf8Error(alloc::string::FromUtf8Error),

    #[cfg(feature = "std")]
    #[error("FromUtf8Error")]
    JsonWebKeyError(jsonwebkey::Error),

    #[cfg(feature = "std")]
    #[error("ReqwestError")]
    ReqwestError(reqwest::Error),

    #[error("DecodeError")]
    Base64DecodeError(base64::DecodeError),

    #[cfg(feature = "serde")]
    #[error("SerdeJsonError")]
    SerdeJsonError(serde_json::Error),
}

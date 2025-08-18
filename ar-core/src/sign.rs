use super::base64::Base64;

#[cfg(feature = "std")]
use jsonwebkey as jwk;

#[cfg(feature = "std")]
use {
    rand::rng,
    rsa::pss::BlindedSigningKey,
    rsa::signature::{RandomizedSigner, SignatureEncoding},
    std::fs,
    std::path::PathBuf,
};

use rsa::pkcs8::DecodePrivateKey;
use rsa::sha2::{Digest, Sha256};
use rsa::traits::PublicKeyParts;
use rsa::{Pss, RsaPrivateKey, RsaPublicKey};

use alloc::str::FromStr;
use alloc::vec::Vec;

use ar_errors::*;

pub trait Signer {
    fn sign(&self, message: &[u8]) -> Result<Base64>;
}

pub trait Verifier {
    fn verify(&self, message: &[u8], signature: &[u8]) -> Result<()>;
}

pub trait Wallet {
    fn wallet_address(&self) -> Base64;
    fn public_key(&self) -> Base64;
}

#[derive(Clone)]
pub struct RSASigner {
    pk: RsaPrivateKey,
    pub_key: RsaPublicKey,
}

impl RSASigner {
    pub fn new(pk: RsaPrivateKey) -> Self {
        let pub_key = pk.to_public_key();
        Self { pk, pub_key }
    }

    #[cfg(feature = "std")]
    pub fn parse_jwt_path(keypair_path: PathBuf) -> Result<Self> {
        let data = fs::read_to_string(keypair_path).unwrap();
        let jwk_parsed: jwk::JsonWebKey = data.parse().map_err(Error::JsonWebKeyError)?;

        Ok(Self::from(jwk_parsed))
    }
}

impl Wallet for RSASigner {
    fn wallet_address(&self) -> Base64 {
        let mut context = rsa::sha2::Sha256::new();
        context.update(&self.public_key().0[..]);
        Base64(context.finalize().to_vec())
    }

    fn public_key(&self) -> Base64 {
        Base64(Vec::from(self.pub_key.n().to_be_bytes()))
    }
}

#[cfg(feature = "std")]
impl From<jwk::JsonWebKey> for RSASigner {
    fn from(jwk: jwk::JsonWebKey) -> Self {
        let pem = jwk.key.to_pem();
        let priv_key = RsaPrivateKey::from_pkcs8_pem(&pem).unwrap();

        Self::new(priv_key)
    }
}

#[cfg(feature = "std")]
impl FromStr for RSASigner {
    type Err = Error;

    fn from_str(str: &str) -> Result<Self> {
        let jwk_parsed: jwk::JsonWebKey = str.parse().unwrap();

        Ok(Self::from(jwk_parsed))
    }
}

#[cfg(feature = "std")]
impl Signer for RSASigner {
    fn sign(&self, message: &[u8]) -> Result<Base64> {
        let signing_key = BlindedSigningKey::<Sha256>::new(self.pk.clone());
        let mut rng = rng();
        let signature = signing_key.sign_with_rng(&mut rng, message);
        Ok(Base64(signature.to_vec()))
    }
}

impl Verifier for RSASigner {
    fn verify(&self, message: &[u8], signature: &[u8]) -> Result<()> {
        let digest = rsa::sha2::Sha256::digest(message).to_vec();
        self.pub_key
            .verify(Pss::new::<Sha256>(), &digest, signature)
            .map(|_| ())
            .map_err(Error::InvalidSignature)
    }
}

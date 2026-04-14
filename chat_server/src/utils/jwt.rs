use std::collections::HashSet;

use anyhow::Result;
use jwt_simple::{claims::Claims, common::VerificationOptions, prelude::{Duration, Ed25519KeyPair, Ed25519PublicKey, EdDSAKeyPairLike}};
use jwt_simple::prelude::*;
use crate::{error::AppError, models::User};

const JWT_ISS: &str = "chat_server";
const JWT_AUD: &str = "chat_client";
const JWT_DURATION: u64 = 60 * 60 * 24 * 7; //  7 days

pub struct EncodingKey(Ed25519KeyPair);
pub struct DecodingKey(Ed25519PublicKey);

impl EncodingKey {
    pub fn load(pem: &str) -> Result<Self> {
        let key = Ed25519KeyPair::from_pem(pem)?;
        Ok(Self(key))
    }

    pub fn sign(&self, user: User) -> Result<String, AppError> {
        let claims = Claims::with_custom_claims(
            user,
            Duration::from_secs(JWT_DURATION)).with_issuer(JWT_ISS).with_audience(JWT_AUD);
        Ok(self.0.sign(claims)?)
    }
}

impl DecodingKey {
    pub fn load(pem: &str) -> Result<Self> {
        let key = Ed25519PublicKey::from_pem(pem)?;
        Ok(Self(key))
    }

    pub fn verify(&self, token: &str) -> Result<User, AppError> {
        let mut opts = VerificationOptions::default();
        opts.allowed_issuers = Some(HashSet::from_strings(&[JWT_ISS]));
        opts.allowed_audiences = Some(HashSet::from_strings(&[JWT_AUD]));
        let claims = self.0.verify_token::<User>(token, Some(opts))?;
        Ok(claims.custom)
    }
}

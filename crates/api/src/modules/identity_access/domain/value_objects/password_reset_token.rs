use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use chrono::{DateTime, Duration, Utc};
use rand::{rngs::OsRng, RngCore};
use shared_kernel::{Result, ValueObject};

use super::hash_token;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PasswordResetToken {
    raw: Option<String>,
    hash: String,
    expires_at: DateTime<Utc>,
}

impl PasswordResetToken {
    pub fn generate(ttl: Duration) -> Result<Self> {
        if ttl <= Duration::zero() {
            return Result::err("expiração do token deve ser positiva");
        }
        let mut bytes = [0u8; 32];
        OsRng.fill_bytes(&mut bytes);
        let raw = URL_SAFE_NO_PAD.encode(bytes);
        let hash = hash_token(&raw);
        Result::ok(Self {
            raw: Some(raw),
            hash,
            expires_at: Utc::now() + ttl,
        })
    }

    pub fn from_hash(hash: impl Into<String>, expires_at: DateTime<Utc>) -> Self {
        Self {
            raw: None,
            hash: hash.into(),
            expires_at,
        }
    }

    pub fn hash_raw(raw: &str) -> String {
        hash_token(raw)
    }

    pub fn raw(&self) -> Option<&str> {
        self.raw.as_deref()
    }

    pub fn hash(&self) -> &str {
        &self.hash
    }

    pub fn expires_at(&self) -> DateTime<Utc> {
        self.expires_at
    }

    pub fn is_expired(&self, now: DateTime<Utc>) -> bool {
        self.expires_at <= now
    }
}

impl ValueObject for PasswordResetToken {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generates_single_use_token_with_hash() {
        let token = PasswordResetToken::generate(Duration::minutes(30)).unwrap();
        let raw = token.raw().expect("raw token");
        assert_eq!(raw.len(), 43);
        assert_eq!(token.hash(), PasswordResetToken::hash_raw(raw));
        assert!(!token.is_expired(Utc::now()));
        assert!(!token.hash().contains(raw));
    }

    #[test]
    fn rejects_non_positive_ttl() {
        assert!(PasswordResetToken::generate(Duration::zero()).is_err());
    }

    #[test]
    fn from_hash_has_no_raw_token() {
        let token = PasswordResetToken::from_hash("abc", Utc::now());
        assert!(token.raw().is_none());
        assert_eq!(token.hash(), "abc");
    }

    #[test]
    fn expired_token_is_detected() {
        let token = PasswordResetToken::from_hash("abc", Utc::now() - Duration::seconds(1));
        assert!(token.is_expired(Utc::now()));
    }
}

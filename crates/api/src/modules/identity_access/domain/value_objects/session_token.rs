use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use chrono::{DateTime, Duration, Utc};
use rand::{rngs::OsRng, RngCore};
use shared_kernel::{Result, ValueObject};

use super::hash_token;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionToken {
    raw: Option<String>,
    hash: String,
    expires_at: DateTime<Utc>,
}

impl SessionToken {
    pub fn generate(ttl: Duration) -> Result<Self> {
        if ttl <= Duration::zero() {
            return Result::err("expiração da sessão deve ser positiva");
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

impl ValueObject for SessionToken {}

impl TryFrom<String> for SessionToken {
    type Error = String;

    fn try_from(value: String) -> std::result::Result<Self, Self::Error> {
        if value.is_empty() {
            return Err("token de sessão não pode ser vazio".to_string());
        }
        Ok(Self {
            raw: Some(value.clone()),
            hash: hash_token(&value),
            expires_at: Utc::now(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generates_opaque_token_with_hash_and_expiry() {
        let token = SessionToken::generate(Duration::hours(8)).unwrap();
        let raw = token.raw().expect("raw token");
        assert_eq!(raw.len(), 43);
        assert_eq!(token.hash(), SessionToken::hash_raw(raw));
        assert!(!token.is_expired(Utc::now()));
        assert!(!token.hash().contains(raw));
    }

    #[test]
    fn rejects_non_positive_ttl() {
        assert!(SessionToken::generate(Duration::zero()).is_err());
        assert!(SessionToken::generate(Duration::seconds(-1)).is_err());
    }

    #[test]
    fn from_hash_has_no_raw_token() {
        let token = SessionToken::from_hash("abc", Utc::now());
        assert!(token.raw().is_none());
        assert_eq!(token.hash(), "abc");
    }

    #[test]
    fn expired_token_is_detected() {
        let token = SessionToken::from_hash("abc", Utc::now() - Duration::seconds(1));
        assert!(token.is_expired(Utc::now()));
    }

    #[test]
    fn try_from_empty_is_rejected() {
        assert!(SessionToken::try_from(String::new()).is_err());
    }

    #[test]
    fn try_from_hashes_raw() {
        let token = SessionToken::try_from("raw-token".to_string()).unwrap();
        assert_eq!(token.hash(), SessionToken::hash_raw("raw-token"));
    }
}

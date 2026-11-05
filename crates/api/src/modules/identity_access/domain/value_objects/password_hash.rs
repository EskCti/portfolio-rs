use argon2::password_hash::{
    rand_core::OsRng, PasswordHash as Argon2PasswordHash, PasswordHasher, PasswordVerifier,
    SaltString,
};
use argon2::Argon2;
use shared_kernel::{Result, ValueObject};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PasswordHash(String);

impl PasswordHash {
    pub fn hash_password(plain: &str) -> Result<Self> {
        if plain.is_empty() {
            return Result::err("senha não pode ser vazia");
        }
        let salt = SaltString::generate(&mut OsRng);
        match Argon2::default().hash_password(plain.as_bytes(), &salt) {
            Ok(hash) => Result::ok(Self(hash.to_string())),
            Err(_) => Result::err("falha ao gerar hash de senha"),
        }
    }

    pub fn from_argon2_phc(raw: impl Into<String>) -> Result<Self> {
        let raw = raw.into();
        if !raw.starts_with("$argon2id$") {
            return Result::err("hash de senha inválido");
        }
        match Argon2PasswordHash::new(&raw) {
            Ok(parsed) if parsed.salt.is_some() && parsed.hash.is_some() => Result::ok(Self(raw)),
            _ => Result::err("hash de senha inválido"),
        }
    }

    pub fn from_legacy_bcrypt(raw: impl Into<String>) -> Result<Self> {
        let raw = raw.into();
        if !is_legacy_bcrypt(&raw) {
            return Result::err("hash bcrypt legado inválido");
        }
        Result::ok(Self(raw))
    }

    pub fn verify(&self, plain: &str) -> bool {
        if self.is_legacy_bcrypt() {
            return bcrypt::verify(plain, &self.0).unwrap_or(false);
        }
        match Argon2PasswordHash::new(&self.0) {
            Ok(parsed) => Argon2::default()
                .verify_password(plain.as_bytes(), &parsed)
                .is_ok(),
            Err(_) => false,
        }
    }

    pub fn needs_rehash(&self) -> bool {
        self.is_legacy_bcrypt()
    }

    pub fn is_legacy_bcrypt(&self) -> bool {
        is_legacy_bcrypt(&self.0)
    }

    pub fn value(&self) -> &str {
        &self.0
    }
}

fn is_legacy_bcrypt(raw: &str) -> bool {
    raw.starts_with("$2a$") || raw.starts_with("$2b$") || raw.starts_with("$2y$")
}

impl ValueObject for PasswordHash {}

impl TryFrom<String> for PasswordHash {
    type Error = String;

    fn try_from(value: String) -> std::result::Result<Self, Self::Error> {
        match Self::from_argon2_phc(value) {
            Result::Ok(hash) => Ok(hash),
            Result::Err(errors) => Err(Result::<()>::fail(errors).errors_message()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hashes_and_verifies_argon2id() {
        let hash = PasswordHash::hash_password("senha-forte-123").unwrap();
        assert!(hash.value().starts_with("$argon2id$"));
        assert!(hash.verify("senha-forte-123"));
        assert!(!hash.verify("outra-senha"));
        assert!(!hash.needs_rehash());
    }

    #[test]
    fn rejects_empty_password() {
        assert!(PasswordHash::hash_password("").is_err());
    }

    #[test]
    fn accepts_legacy_bcrypt_and_requires_rehash() {
        let bcrypt_hash = bcrypt::hash("senha-legada", 4).unwrap();
        let hash = PasswordHash::from_legacy_bcrypt(bcrypt_hash).unwrap();
        assert!(hash.is_legacy_bcrypt());
        assert!(hash.needs_rehash());
        assert!(hash.verify("senha-legada"));
        assert!(!hash.verify("errada"));
    }

    #[test]
    fn rejects_invalid_legacy_hash() {
        assert!(PasswordHash::from_legacy_bcrypt("texto-puro").is_err());
    }

    #[test]
    fn rejects_invalid_argon2_phc() {
        assert!(PasswordHash::from_argon2_phc("$argon2id$invalido").is_err());
        assert!(PasswordHash::from_argon2_phc("$2y$10$abc").is_err());
    }

    #[test]
    fn try_from_maps_errors() {
        assert!(PasswordHash::try_from("invalido".to_string()).is_err());
    }

    #[test]
    fn try_from_accepts_valid_phc() {
        let hash = PasswordHash::hash_password("senha-forte-123").unwrap();
        let parsed = PasswordHash::try_from(hash.value().to_string()).unwrap();
        assert_eq!(parsed, hash);
    }
}

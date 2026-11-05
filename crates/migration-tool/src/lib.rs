//! Ferramentas de migração do legado para o alvo.
//!
//! A fase 1 importa apenas a credencial do administrador
//! (`config.email`/`config.senha`) para `identity_access.admin_user`.

use api::modules::identity_access::domain::value_objects::PasswordHash;
use shared_kernel::vo::Email;
use shared_kernel::Result;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LegacyCredential {
    pub email: Email,
    pub password_hash: PasswordHash,
}

pub struct LegacyCredentialMapper;

impl LegacyCredentialMapper {
    pub fn map(email: &str, senha: &str) -> Result<LegacyCredential> {
        let email = match Email::try_new(email) {
            Result::Ok(email) => email,
            Result::Err(errors) => return Result::Err(errors),
        };
        let password_hash = match PasswordHash::from_legacy_bcrypt(senha) {
            Result::Ok(hash) => hash,
            Result::Err(errors) => return Result::Err(errors),
        };
        Result::ok(LegacyCredential {
            email,
            password_hash,
        })
    }
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct ImportReport {
    pub imported: usize,
    pub skipped: usize,
    pub exceptions: Vec<String>,
}

impl ImportReport {
    pub fn exception(&mut self, message: impl Into<String>) {
        self.exceptions.push(message.into());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BCRYPT_HASH: &str = "$2y$10$abcdefghijklmnopqrstuvwxyz0123456789ABCDEFGHIJKLMNOPQ";

    #[test]
    fn maps_valid_bcrypt_credential() {
        let credential = LegacyCredentialMapper::map(" Admin@Example.com ", BCRYPT_HASH).unwrap();
        assert_eq!(credential.email.value(), "admin@example.com");
        assert!(credential.password_hash.is_legacy_bcrypt());
        assert_eq!(credential.password_hash.value(), BCRYPT_HASH);
    }

    #[test]
    fn rejects_invalid_email() {
        assert!(LegacyCredentialMapper::map("invalido", BCRYPT_HASH).is_err());
    }

    #[test]
    fn rejects_non_bcrypt_hash() {
        assert!(LegacyCredentialMapper::map("admin@example.com", "texto-puro").is_err());
    }

    #[test]
    fn report_collects_exceptions() {
        let mut report = ImportReport::default();
        report.exception("e-mail inválido");
        assert_eq!(report.exceptions.len(), 1);
    }
}

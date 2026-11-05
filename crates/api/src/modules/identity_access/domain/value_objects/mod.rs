mod password_hash;
mod password_reset_token;
mod session_token;

pub use password_hash::PasswordHash;
pub use password_reset_token::PasswordResetToken;
pub use session_token::SessionToken;

use sha2::{Digest, Sha256};

pub(crate) fn hash_token(raw: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(raw.as_bytes());
    hex::encode(hasher.finalize())
}

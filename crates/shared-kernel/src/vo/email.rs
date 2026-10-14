use crate::{DomainError, Result, ValueObject};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Email(String);

impl Email {
    pub fn try_new(raw: impl AsRef<str>) -> Result<Self> {
        let normalized = raw.as_ref().trim().to_lowercase();
        let mut errors = Vec::new();

        if normalized.is_empty() {
            errors.push(DomainError::new("email must not be empty"));
        }
        if normalized.len() > 254 {
            errors.push(DomainError::new("email must not exceed 254 characters"));
        }
        let parts: Vec<&str> = normalized.split('@').collect();
        if parts.len() != 2 || parts[0].is_empty() || parts[1].is_empty() {
            errors.push(DomainError::new("email must have format local@domain"));
        } else if !parts[1].contains('.') || parts[1].starts_with('.') || parts[1].ends_with('.') {
            errors.push(DomainError::new("email domain must have a valid format"));
        }

        if !errors.is_empty() {
            return Result::Err(errors);
        }
        Result::Ok(Self(normalized))
    }

    pub fn value(&self) -> &str {
        &self.0
    }
}

impl ValueObject for Email {}

impl std::fmt::Display for Email {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl TryFrom<String> for Email {
    type Error = String;

    fn try_from(value: String) -> std::result::Result<Self, Self::Error> {
        match Self::try_new(value) {
            Result::Ok(email) => Ok(email),
            Result::Err(errors) => Err(errors
                .into_iter()
                .map(|e| e.0)
                .collect::<Vec<_>>()
                .join("; ")),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_to_lowercase_and_trims() {
        let email = Email::try_new("  Admin@Example.COM ").unwrap();
        assert_eq!(email.value(), "admin@example.com");
    }

    #[test]
    fn rejects_empty() {
        assert!(Email::try_new("").is_err());
        assert!(Email::try_new("   ").is_err());
    }

    #[test]
    fn rejects_missing_at() {
        assert!(Email::try_new("userexample.com").is_err());
    }

    #[test]
    fn rejects_multiple_at() {
        assert!(Email::try_new("a@b@c.com").is_err());
    }

    #[test]
    fn rejects_empty_parts() {
        assert!(Email::try_new("@example.com").is_err());
        assert!(Email::try_new("user@").is_err());
    }

    #[test]
    fn rejects_domain_without_dot() {
        assert!(Email::try_new("user@localhost").is_err());
    }

    #[test]
    fn rejects_too_long() {
        let local = "a".repeat(250);
        assert!(Email::try_new(format!("{local}@example.com")).is_err());
    }

    #[test]
    fn accepts_valid() {
        assert!(Email::try_new("user+tag@sub.example.com.br").is_ok());
    }

    #[test]
    fn display_shows_value() {
        let email = Email::try_new("a@b.co").unwrap();
        assert_eq!(email.to_string(), "a@b.co");
    }

    #[test]
    fn try_from_string_maps_errors() {
        let err = Email::try_from("invalid".to_string()).unwrap_err();
        assert!(err.contains("local@domain"));
    }

    #[test]
    fn try_from_string_ok() {
        let email = Email::try_from("User@Example.com".to_string()).unwrap();
        assert_eq!(email.value(), "user@example.com");
    }
}

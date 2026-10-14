use crate::{DomainError, Result, ValueObject};

/// Person name: non-empty, at most 50 characters, trimmed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PersonName(String);

impl PersonName {
    pub const MAX_LEN: usize = 50;

    pub fn try_new(raw: impl AsRef<str>) -> Result<Self> {
        let trimmed = raw.as_ref().trim().to_string();
        let mut errors = Vec::new();

        if trimmed.is_empty() {
            errors.push(DomainError::new("name must not be empty"));
        }
        if trimmed.chars().count() > Self::MAX_LEN {
            errors.push(DomainError::new(format!(
                "name must not exceed {} characters",
                Self::MAX_LEN
            )));
        }

        if !errors.is_empty() {
            return Result::Err(errors);
        }
        Result::Ok(Self(trimmed))
    }

    pub fn value(&self) -> &str {
        &self.0
    }
}

impl ValueObject for PersonName {}

impl std::fmt::Display for PersonName {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl TryFrom<String> for PersonName {
    type Error = String;

    fn try_from(value: String) -> std::result::Result<Self, Self::Error> {
        match Self::try_new(value) {
            Result::Ok(name) => Ok(name),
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
    fn trims_whitespace() {
        let name = PersonName::try_new("  Ada Lovelace  ").unwrap();
        assert_eq!(name.value(), "Ada Lovelace");
    }

    #[test]
    fn rejects_empty() {
        assert!(PersonName::try_new("").is_err());
        assert!(PersonName::try_new("   ").is_err());
    }

    #[test]
    fn rejects_over_max_len() {
        let long = "a".repeat(51);
        assert!(PersonName::try_new(long).is_err());
    }

    #[test]
    fn accepts_exact_max_len() {
        let exact = "a".repeat(50);
        assert!(PersonName::try_new(exact).is_ok());
    }

    #[test]
    fn counts_chars_not_bytes() {
        let accented = "José da Conceição".to_string();
        assert!(PersonName::try_new(accented).is_ok());
    }

    #[test]
    fn try_from_string_maps_errors() {
        let err = PersonName::try_from("".to_string()).unwrap_err();
        assert!(err.contains("empty"));
    }

    #[test]
    fn display_writes_value() {
        let name = PersonName::try_new("Ada Lovelace").unwrap();
        assert_eq!(name.to_string(), "Ada Lovelace");
    }

    #[test]
    fn try_from_string_ok() {
        let name = PersonName::try_from("Ada Lovelace".to_string()).unwrap();
        assert_eq!(name.value(), "Ada Lovelace");
    }
}

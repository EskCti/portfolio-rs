use crate::{DomainError, Result, ValueObject};

/// Brazilian phone number: DDD (2 digits) + 8 or 9 digits.
/// Stores digits only, no formatting.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PhoneNumberBr(String);

impl PhoneNumberBr {
    pub fn try_new(raw: impl AsRef<str>) -> Result<Self> {
        let mut digits: String = raw
            .as_ref()
            .chars()
            .filter(|c| c.is_ascii_digit())
            .collect();
        // Accept inputs with the BR country code (55) and normalize it away.
        if digits.len() >= 12 && digits.starts_with("55") {
            digits = digits[2..].to_string();
        }
        let mut errors = Vec::new();

        if digits.len() != 10 && digits.len() != 11 {
            errors.push(DomainError::new(
                "phone must have 10 digits (DDD + 8) or 11 digits (DDD + 9 + 8)",
            ));
        } else {
            let ddd = &digits[..2];
            match ddd.parse::<u8>() {
                Ok(n) if (11..=99).contains(&n) => {}
                _ => errors.push(DomainError::new(
                    "phone DDD must be a valid Brazilian area code (11-99)",
                )),
            }
            if digits.len() == 11 && !digits[2..].starts_with('9') {
                errors.push(DomainError::new(
                    "phone with 11 digits must have 9 as the first digit of the number",
                ));
            }
        }

        if !errors.is_empty() {
            return Result::Err(errors);
        }
        Result::Ok(Self(digits))
    }

    /// RN-009: WhatsApp link is `55` + digits.
    pub fn whatsapp_link(&self) -> String {
        format!("https://api.whatsapp.com/send?phone=55{}", self.0)
    }

    pub fn digits(&self) -> &str {
        &self.0
    }
}

impl ValueObject for PhoneNumberBr {}

impl std::fmt::Display for PhoneNumberBr {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl TryFrom<String> for PhoneNumberBr {
    type Error = String;

    fn try_from(value: String) -> std::result::Result<Self, Self::Error> {
        match Self::try_new(value) {
            Result::Ok(phone) => Ok(phone),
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
    fn accepts_mobile_with_nine() {
        let phone = PhoneNumberBr::try_new("(11) 98765-4321").unwrap();
        assert_eq!(phone.digits(), "11987654321");
    }

    #[test]
    fn accepts_landline() {
        let phone = PhoneNumberBr::try_new("1132324444").unwrap();
        assert_eq!(phone.digits(), "1132324444");
    }

    #[test]
    fn strips_non_digit_characters_and_country_code() {
        let phone = PhoneNumberBr::try_new("+55 (11) 9 8765-4321").unwrap();
        assert_eq!(phone.digits(), "11987654321");
    }

    #[test]
    fn rejects_too_short() {
        assert!(PhoneNumberBr::try_new("119876").is_err());
    }

    #[test]
    fn rejects_too_long() {
        assert!(PhoneNumberBr::try_new("119876543210").is_err());
    }

    #[test]
    fn rejects_zero_ddd() {
        assert!(PhoneNumberBr::try_new("00987654321").is_err());
    }

    #[test]
    fn rejects_mobile_without_nine() {
        // 11 digits but first digit of the number is 8 — invalid mobile
        assert!(PhoneNumberBr::try_new("11876543210").is_err());
    }

    #[test]
    fn whatsapp_link_prefixes_55() {
        let phone = PhoneNumberBr::try_new("11987654321").unwrap();
        assert_eq!(
            phone.whatsapp_link(),
            "https://api.whatsapp.com/send?phone=5511987654321"
        );
    }

    #[test]
    fn try_from_string_maps_errors() {
        let err = PhoneNumberBr::try_from("abc".to_string()).unwrap_err();
        assert!(err.contains("10 digits"));
    }

    #[test]
    fn display_writes_stored_value() {
        let phone = PhoneNumberBr::try_new("(11) 98765-4321").unwrap();
        assert_eq!(phone.to_string(), phone.digits());
    }

    #[test]
    fn try_from_string_ok() {
        let phone = PhoneNumberBr::try_from("11987654321".to_string()).unwrap();
        assert_eq!(phone.digits(), "11987654321");
    }
}

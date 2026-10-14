use crate::{DomainError, Result, ValueObject};

/// Server-generated image file name. Extensions allowlist: png, jpg, jpeg, gif, webp (INV-CAT-3).
/// The client never chooses the final name — the server generates it (RN-006, closes DT-005).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImageFileName(String);

impl ImageFileName {
    pub const PLACEHOLDER: &'static str = "sem-foto.jpg";

    const ALLOWED_EXTENSIONS: [&'static str; 5] = ["png", "jpg", "jpeg", "gif", "webp"];
    const MAX_LEN: usize = 255;

    pub fn try_new(raw: impl AsRef<str>) -> Result<Self> {
        let name = raw.as_ref().trim();
        let mut errors = Vec::new();

        if name.is_empty() {
            errors.push(DomainError::new("image file name must not be empty"));
        }
        if name.len() > Self::MAX_LEN {
            errors.push(DomainError::new("image file name is too long"));
        }
        if name.contains('/') || name.contains('\\') || name.contains("..") {
            errors.push(DomainError::new(
                "image file name must not contain path separators",
            ));
        }
        if name.starts_with('.') {
            errors.push(DomainError::new(
                "image file name must not start with a dot",
            ));
        }
        let ext = name.rsplit('.').next().unwrap_or("").to_lowercase();
        if name.contains('.') && !Self::ALLOWED_EXTENSIONS.contains(&ext.as_str()) {
            errors.push(DomainError::new(format!(
                "image extension must be one of: {}",
                Self::ALLOWED_EXTENSIONS.join(", ")
            )));
        }

        if !errors.is_empty() {
            return Result::Err(errors);
        }
        Result::Ok(Self(name.to_string()))
    }

    /// The default image used when no upload exists.
    pub fn placeholder() -> Self {
        Self(Self::PLACEHOLDER.to_string())
    }

    pub fn is_placeholder(&self) -> bool {
        self.0 == Self::PLACEHOLDER
    }

    pub fn extension(&self) -> Option<&str> {
        if self.0.contains('.') {
            Some(self.0.rsplit('.').next().unwrap_or(""))
        } else {
            None
        }
    }

    pub fn value(&self) -> &str {
        &self.0
    }
}

impl ValueObject for ImageFileName {}

impl std::fmt::Display for ImageFileName {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl TryFrom<String> for ImageFileName {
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
    fn accepts_allowed_extensions() {
        for ext in ["png", "jpg", "jpeg", "gif", "webp", "PNG", "JPG"] {
            let name = format!("photo.{ext}");
            assert!(
                ImageFileName::try_new(&name).is_ok(),
                "should accept {name}"
            );
        }
    }

    #[test]
    fn rejects_disallowed_extension() {
        assert!(ImageFileName::try_new("photo.svg").is_err());
        assert!(ImageFileName::try_new("photo.php").is_err());
        assert!(ImageFileName::try_new("photo.exe").is_err());
        assert!(ImageFileName::try_new("photo.tiff").is_err());
    }

    #[test]
    fn rejects_path_traversal() {
        assert!(ImageFileName::try_new("../etc/passwd.png").is_err());
        assert!(ImageFileName::try_new("a\\b.png").is_err());
        assert!(ImageFileName::try_new("dir/photo.png").is_err());
    }

    #[test]
    fn rejects_empty() {
        assert!(ImageFileName::try_new("").is_err());
    }

    #[test]
    fn rejects_leading_dot() {
        assert!(ImageFileName::try_new(".hidden.png").is_err());
    }

    #[test]
    fn placeholder_is_recognized() {
        let p = ImageFileName::placeholder();
        assert!(p.is_placeholder());
        assert_eq!(p.extension(), Some("jpg"));
        assert_eq!(p.value(), "sem-foto.jpg");
    }

    #[test]
    fn extension_returns_lowercase_ext_as_stored() {
        let img = ImageFileName::try_new("abc.webp").unwrap();
        assert_eq!(img.extension(), Some("webp"));
    }

    #[test]
    fn try_from_string_maps_errors() {
        let err = ImageFileName::try_from("x.svg".to_string()).unwrap_err();
        assert!(err.contains("extension"));
    }

    #[test]
    fn rejects_too_long() {
        let long = format!("{}.png", "a".repeat(300));
        assert!(ImageFileName::try_new(long).is_err());
    }

    #[test]
    fn extension_none_when_no_dot() {
        let img = ImageFileName::try_new("fotografia").unwrap();
        assert_eq!(img.extension(), None);
    }

    #[test]
    fn display_writes_value() {
        let img = ImageFileName::try_new("photo.png").unwrap();
        assert_eq!(img.to_string(), "photo.png");
    }

    #[test]
    fn try_from_string_ok() {
        let img = ImageFileName::try_from("photo.png".to_string()).unwrap();
        assert_eq!(img.value(), "photo.png");
    }
}

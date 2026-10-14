use crate::ValueObject;

/// How a piece of media is rendered: as an image or as a video embed (RN-003).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MediaMode {
    Image,
    Video,
}

impl MediaMode {
    /// Maps the legacy DB strings `'Imagem'` / `'Vídeo'` to the enum.
    pub fn from_legacy(raw: &str) -> Option<Self> {
        match raw.trim().to_lowercase().as_str() {
            "imagem" | "image" => Some(Self::Image),
            "vídeo" | "video" => Some(Self::Video),
            _ => None,
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Image => "image",
            Self::Video => "video",
        }
    }
}

impl ValueObject for MediaMode {}

impl std::fmt::Display for MediaMode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_legacy_strings() {
        assert_eq!(MediaMode::from_legacy("Imagem"), Some(MediaMode::Image));
        assert_eq!(MediaMode::from_legacy("Vídeo"), Some(MediaMode::Video));
        assert_eq!(MediaMode::from_legacy("video"), Some(MediaMode::Video));
    }

    #[test]
    fn rejects_unknown() {
        assert_eq!(MediaMode::from_legacy("audio"), None);
        assert_eq!(MediaMode::from_legacy(""), None);
    }

    #[test]
    fn as_str_round_trips() {
        assert_eq!(MediaMode::Image.as_str(), "image");
        assert_eq!(MediaMode::Video.as_str(), "video");
    }

    #[test]
    fn from_legacy_trims_and_lowercases() {
        assert_eq!(MediaMode::from_legacy("  Imagem  "), Some(MediaMode::Image));
        assert_eq!(MediaMode::from_legacy("IMAGE"), Some(MediaMode::Image));
        assert_eq!(MediaMode::from_legacy("Vídeo"), Some(MediaMode::Video));
    }

    #[test]
    fn display_matches_as_str() {
        assert_eq!(MediaMode::Image.to_string(), "image");
        assert_eq!(MediaMode::Video.to_string(), "video");
    }
}

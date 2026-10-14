use url::Url;

use crate::vo::image_file_name::ImageFileName;
use crate::vo::media_mode::MediaMode;
use crate::{DomainError, Result, ValueObject};

/// External embed URL (video). Only http(s) schemes are accepted.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EmbedUrl(String);

impl EmbedUrl {
    pub fn try_new(raw: impl AsRef<str>) -> Result<Self> {
        let trimmed = raw.as_ref().trim();
        let mut errors = Vec::new();

        match Url::parse(trimmed) {
            Ok(url) => {
                if url.scheme() != "http" && url.scheme() != "https" {
                    errors.push(DomainError::new("embed URL must use http or https"));
                }
            }
            Err(_) => errors.push(DomainError::new("embed URL is not a valid URL")),
        }

        if !errors.is_empty() {
            return Result::Err(errors);
        }
        Result::Ok(Self(trimmed.to_string()))
    }

    pub fn value(&self) -> &str {
        &self.0
    }
}

impl ValueObject for EmbedUrl {}

impl std::fmt::Display for EmbedUrl {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

/// Media reference: either a server-side image or an external video embed (INV-CP-2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MediaRef {
    Image(ImageFileName),
    Video(EmbedUrl),
}

impl MediaRef {
    pub fn image(file_name: ImageFileName) -> Self {
        Self::Image(file_name)
    }

    pub fn video(url: EmbedUrl) -> Self {
        Self::Video(url)
    }

    /// The media mode implied by the variant present.
    pub fn mode(&self) -> MediaMode {
        match self {
            Self::Image(_) => MediaMode::Image,
            Self::Video(_) => MediaMode::Video,
        }
    }

    /// INV-CP-2: the declared mode must be coherent with the data present.
    pub fn matches_mode(&self, mode: MediaMode) -> bool {
        self.mode() == mode
    }

    /// Value for rendering: file name for images, URL for videos.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Image(file_name) => file_name.value(),
            Self::Video(url) => url.value(),
        }
    }
}

impl ValueObject for MediaRef {}

#[cfg(test)]
mod tests {
    use super::*;

    fn image_ref() -> MediaRef {
        MediaRef::image(ImageFileName::try_new("foto.png").unwrap())
    }

    fn video_ref() -> MediaRef {
        MediaRef::video(EmbedUrl::try_new("https://www.youtube.com/watch?v=abc").unwrap())
    }

    #[test]
    fn embed_url_accepts_https() {
        assert!(EmbedUrl::try_new("https://youtu.be/abc").is_ok());
    }

    #[test]
    fn embed_url_accepts_http() {
        assert!(EmbedUrl::try_new("http://example.com/embed").is_ok());
    }

    #[test]
    fn embed_url_rejects_javascript_scheme() {
        assert!(EmbedUrl::try_new("javascript:alert(1)").is_err());
    }

    #[test]
    fn embed_url_rejects_garbage() {
        assert!(EmbedUrl::try_new("not a url").is_err());
    }

    #[test]
    fn image_mode_is_coherent() {
        let media = image_ref();
        assert_eq!(media.mode(), MediaMode::Image);
        assert!(media.matches_mode(MediaMode::Image));
        assert!(!media.matches_mode(MediaMode::Video));
    }

    #[test]
    fn video_mode_is_coherent() {
        let media = video_ref();
        assert_eq!(media.mode(), MediaMode::Video);
        assert!(media.matches_mode(MediaMode::Video));
        assert!(!media.matches_mode(MediaMode::Image));
    }

    #[test]
    fn as_str_returns_file_or_url() {
        assert_eq!(image_ref().as_str(), "foto.png");
        assert_eq!(video_ref().as_str(), "https://www.youtube.com/watch?v=abc");
    }

    #[test]
    fn embed_url_display_writes_value() {
        let url = EmbedUrl::try_new("https://youtu.be/abc").unwrap();
        assert_eq!(url.to_string(), "https://youtu.be/abc");
    }

    #[test]
    fn embed_url_value_returns_inner() {
        let url = EmbedUrl::try_new("https://youtu.be/abc").unwrap();
        assert_eq!(url.value(), "https://youtu.be/abc");
    }
}

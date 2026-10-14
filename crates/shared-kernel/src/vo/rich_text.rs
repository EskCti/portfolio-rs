use ammonia::Builder;

use crate::{DomainError, Result, ValueObject};

/// Rich text HTML, sanitized on construction with a tag allowlist (DEC-P05).
/// Allowlist: b, i, u, a, ul, ol, li, p, br, img, h1..h4, font, div.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RichText(String);

impl RichText {
    pub const MAX_LEN: usize = 65_535;

    pub fn try_new(raw: impl AsRef<str>) -> Result<Self> {
        let source = raw.as_ref();
        let mut errors = Vec::new();

        if source.chars().count() > Self::MAX_LEN {
            errors.push(DomainError::new(format!(
                "rich text must not exceed {} characters",
                Self::MAX_LEN
            )));
        }

        if !errors.is_empty() {
            return Result::Err(errors);
        }

        let sanitized = Self::sanitize(source);
        Result::Ok(Self(sanitized))
    }

    fn sanitize(html: &str) -> String {
        const TAGS: [&str; 15] = [
            "b", "i", "u", "a", "ul", "ol", "li", "p", "br", "img", "h1", "h2", "h3", "h4", "font",
        ];
        // div is allowed but not in the list above; include it here
        let mut builder = Builder::default();
        builder
            .tags(TAGS.iter().copied().chain(std::iter::once("div")).collect())
            .link_rel(Some("noopener noreferrer"))
            .url_schemes(["http", "https", "mailto"].into_iter().collect());
        builder.clean(html).to_string()
    }

    pub fn value(&self) -> &str {
        &self.0
    }

    pub fn is_empty(&self) -> bool {
        self.0.trim().is_empty()
    }
}

impl ValueObject for RichText {}

impl std::fmt::Display for RichText {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl TryFrom<String> for RichText {
    type Error = String;

    fn try_from(value: String) -> std::result::Result<Self, Self::Error> {
        match Self::try_new(value) {
            Result::Ok(text) => Ok(text),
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
    fn keeps_allowed_tags() {
        let rt = RichText::try_new("<p>Olá <b>mundo</b></p>").unwrap();
        assert_eq!(rt.value(), "<p>Olá <b>mundo</b></p>");
    }

    #[test]
    fn strips_script_tags() {
        let rt = RichText::try_new("<p>hi</p><script>alert(1)</script>").unwrap();
        assert!(!rt.value().contains("script"));
        assert!(rt.value().contains("hi"));
    }

    #[test]
    fn strips_event_handlers() {
        let rt = RichText::try_new("<b onclick=\"steal()\">x</b>").unwrap();
        assert!(!rt.value().contains("onclick"));
        assert!(rt.value().contains("<b>x</b>"));
    }

    #[test]
    fn blocks_javascript_urls() {
        let rt = RichText::try_new(r#"<a href="javascript:alert(1)">x</a>"#).unwrap();
        assert!(!rt.value().contains("javascript"));
    }

    #[test]
    fn keeps_http_urls_and_adds_rel() {
        let rt = RichText::try_new(r#"<a href="https://example.com">x</a>"#).unwrap();
        assert!(rt.value().contains("https://example.com"));
        assert!(rt.value().contains("noopener"));
    }

    #[test]
    fn keeps_img_with_src() {
        let rt = RichText::try_new(r#"<img src="/media/foto.png" alt="foto">"#).unwrap();
        assert!(rt.value().contains("/media/foto.png"));
        assert!(rt.value().contains("alt"));
    }

    #[test]
    fn allows_font_and_div() {
        let rt = RichText::try_new(r#"<div><font color="red">t</font></div>"#).unwrap();
        assert!(rt.value().contains("font"));
        assert!(rt.value().contains("div"));
    }

    #[test]
    fn allows_headings_and_lists() {
        let rt = RichText::try_new("<h1>t</h1><ul><li>a</li></ul>").unwrap();
        assert!(rt.value().contains("<h1>"));
        assert!(rt.value().contains("<li>"));
    }

    #[test]
    fn rejects_too_long() {
        let long = "a".repeat(RichText::MAX_LEN + 1);
        assert!(RichText::try_new(long).is_err());
    }

    #[test]
    fn empty_is_empty() {
        let rt = RichText::try_new("").unwrap();
        assert!(rt.is_empty());
    }

    #[test]
    fn strips_iframe() {
        let rt =
            RichText::try_new(r#"<iframe src="https://evil.example"></iframe><p>ok</p>"#).unwrap();
        assert!(!rt.value().contains("iframe"));
        assert!(rt.value().contains("ok"));
    }

    #[test]
    fn display_writes_sanitized_value() {
        let rt = RichText::try_new("<p>oi</p>").unwrap();
        assert_eq!(rt.to_string(), "<p>oi</p>");
    }

    #[test]
    fn non_empty_is_not_empty() {
        let rt = RichText::try_new("<p>x</p>").unwrap();
        assert!(!rt.is_empty());
    }

    #[test]
    fn whitespace_only_is_empty() {
        let rt = RichText::try_new("   ").unwrap();
        assert!(rt.is_empty());
    }

    #[test]
    fn try_from_string_ok() {
        let rt = RichText::try_from("<p>oi</p>".to_string()).unwrap();
        assert_eq!(rt.value(), "<p>oi</p>");
    }

    #[test]
    fn try_from_string_err_joins_messages() {
        let long = "a".repeat(RichText::MAX_LEN + 1);
        let err = RichText::try_from(long).unwrap_err();
        assert!(err.contains("must not exceed"));
    }
}

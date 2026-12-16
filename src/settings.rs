//! Settings of one device. They live in cookies, so the server sends pages that already match
//! them and nothing moves after loading.
use axum::{extract::FromRequestParts, http::request::Parts};
use std::convert::Infallible;

pub struct Setting {
    pub key: &'static str,
    pub label: &'static str,
    pub default: &'static str,
    /// Value and label.
    pub options: &'static [(&'static str, &'static str)],
}

pub const ALL: [Setting; 6] = [
    Setting {
        key: "quality", default: "original",
        label: "Image quality",
        options: &[("original", "Original"), ("medium", "Medium"), ("low", "Low")],
    },
    Setting {
        key: "width", default: "normal",
        label: "Page width on large screens",
        options: &[("narrow", "Narrow"), ("normal", "Normal"), ("wide", "Wide"), ("full", "Full")],
    },
    Setting { key: "gap", default: "none", label: "Gap between pages", options: &[("none", "None"), ("small", "Small"), ("large", "Large")] },
    Setting {
        key: "ahead", default: "early",
        label: "Load the next chapter",
        options: &[("early", "Early"), ("late", "Near the end")],
    },
    Setting { key: "bars", default: "hide", label: "Reader bars", options: &[("hide", "Hide while scrolling"), ("keep", "Always show")] },
    Setting { key: "covers", default: "medium", label: "Cover size", options: &[("small", "Small"), ("medium", "Medium"), ("large", "Large")] },
];

pub const COOKIE_PREFIX: &str = "yomu_";

/// The chosen value of each entry in `ALL`.
#[derive(Clone)]
pub struct Settings([&'static str; ALL.len()]);

impl Default for Settings {
    fn default() -> Self {
        Self(ALL.map(|setting| setting.default))
    }
}

impl Settings {
    /// Unknown names and values are ignored: cookies can hold anything.
    fn from_cookies(header: &str) -> Self {
        let mut settings = Self::default();
        for (name, value) in header.split(';').filter_map(|cookie| cookie.trim().split_once('=')) {
            let Some(key) = name.strip_prefix(COOKIE_PREFIX) else { continue };
            let Some(index) = ALL.iter().position(|setting| setting.key == key) else { continue };
            if let Some((known, _)) = ALL[index].options.iter().find(|(option, _)| *option == value) {
                settings.0[index] = known;
            }
        }
        settings
    }

    pub fn get(&self, key: &str) -> &'static str {
        ALL.iter().position(|setting| setting.key == key).map_or("", |index| self.0[index])
    }
}

impl<S: Sync> FromRequestParts<S> for Settings {
    type Rejection = Infallible;

    async fn from_request_parts(parts: &mut Parts, _: &S) -> Result<Self, Infallible> {
        let cookies: Vec<_> = parts.headers.get_all("cookie").iter().filter_map(|c| c.to_str().ok()).collect();
        Ok(Self::from_cookies(&cookies.join(";")))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_known_values_and_ignores_the_rest() {
        let settings = Settings::from_cookies("other=1; yomu_gap=small; yomu_width=\"><script>; yomu_nope=1; yomu_quality=low");
        assert_eq!((settings.get("gap"), settings.get("width"), settings.get("quality")), ("small", "normal", "low"));
    }

    #[test]
    fn starts_with_the_defaults() {
        let settings = Settings::from_cookies("");
        assert!(ALL.iter().all(|s| settings.get(s.key) == s.default));
        assert!(ALL.iter().all(|s| s.options.iter().any(|(value, _)| *value == s.default)));
    }
}

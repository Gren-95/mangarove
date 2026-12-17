//! Exact search: the words that were typed, whole and in that order. Sources answer with
//! anything that looks a little alike, so their results are checked here.
use unicode_normalization::{char::is_combining_mark, UnicodeNormalization};

/// From here on characters are mostly Chinese, Japanese and Korean, which do not put spaces between words.
const FIRST_UNSPACED: char = '\u{2E80}';

/// Lower case, without accents and punctuation, one space between words. Keep in step with web/library.js.
pub fn key(text: &str) -> String {
    let plain: String = text
        .nfkd()
        .filter(|c| !is_combining_mark(*c) && !matches!(c, '\'' | '\u{2019}' | '`'))
        .flat_map(char::to_lowercase)
        .map(|c| if c.is_alphanumeric() { c } else { ' ' })
        .collect();
    plain.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// `is_typing` lets the last word be unfinished.
pub fn is_match(title: &str, search: &str, is_typing: bool) -> bool {
    let (title, search) = (key(title), key(search));
    if search.chars().any(|c| c >= FIRST_UNSPACED) {
        return title.contains(&search);
    }
    let end = if is_typing { "" } else { " " };
    search.is_empty() || format!(" {title} ").contains(&format!(" {search}{end}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn needs_the_whole_words_in_order() {
        assert!(is_match("The Solo Leveling: Ragnarok", "solo leveling", false));
        assert!(!is_match("Leveling Solo", "solo leveling", false));
        assert!(!is_match("Solo Max-Level Newbie", "solo leveling", false));
        assert!(!is_match("Heartless", "heart", false));
    }

    #[test]
    fn ignores_case_accents_and_punctuation() {
        assert!(is_match("I’m the Café-Owner!", "im the cafe owner", false));
        assert!(is_match("Re:Zero", "re zero", false));
        assert!(is_match("Anything", " !? ", false));
    }

    #[test]
    fn the_last_word_may_be_unfinished_while_typing() {
        assert!(is_match("The Regressed Knight", "the re", true));
        assert!(!is_match("The Regressed Knight", "the re", false));
        assert!(!is_match("Other Regressed", "the re", true));
    }

    #[test]
    fn finds_parts_of_text_without_spaces() {
        assert!(is_match("進撃の巨人", "巨人", false));
    }
}

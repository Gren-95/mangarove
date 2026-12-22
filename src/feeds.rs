//! Read-only outputs for feed readers and dashboards, which cannot sign in through a login
//! page: they get an address with a long random key in it. The key opens nothing but these.
use crate::locked::Locked;
use crate::suwayomi::{Card, Update};
use std::path::PathBuf;
use std::sync::Mutex;

pub struct Key {
    file: PathBuf,
    key: Mutex<Option<String>>,
}

impl Key {
    pub fn new(file: PathBuf) -> Self {
        let key = std::fs::read_to_string(&file).ok().map(|k| k.trim().to_string()).filter(|k| k.len() == 64);
        Self { file, key: Mutex::new(key) }
    }

    pub fn get(&self) -> Option<String> {
        self.key.locked().clone()
    }

    /// A new key; the old address stops working.
    pub fn renew(&self) -> Result<String, String> {
        let mut bytes = [0u8; 32];
        use std::io::Read;
        std::fs::File::open("/dev/urandom").and_then(|mut f| f.read_exact(&mut bytes)).map_err(|e| e.to_string())?;
        let key: String = bytes.iter().map(|b| format!("{b:02x}")).collect();
        crate::store::write_bytes(&self.file, key.as_bytes())?;
        *self.key.locked() = Some(key.clone());
        Ok(key)
    }

    pub fn remove(&self) {
        let _ = std::fs::remove_file(&self.file);
        *self.key.locked() = None;
    }

    /// Compared in constant time, so the answer time tells nothing about the key.
    pub fn opens(&self, given: &str) -> bool {
        let Some(key) = self.get() else { return false };
        given.len() == key.len() && given.bytes().zip(key.bytes()).fold(0u8, |acc, (a, b)| acc | (a ^ b)) == 0
    }
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;").replace('\'', "&apos;")
}

fn rfc3339(seconds: i64) -> String {
    jiff::Timestamp::from_second(seconds).unwrap_or_default().strftime("%Y-%m-%dT%H:%M:%SZ").to_string()
}

/// An Atom feed of new chapters. `site` is the address of Mangarove, `covers` where the covers of
/// this key are. With `grouped`, chapters of one title that came together are one entry.
pub fn atom(title: &str, updates: &[Update], site: &str, covers: &str, grouped: bool) -> (String, i64) {
    let seconds = |u: &Update| u.fetched_at.parse::<i64>().unwrap_or(0);
    let newest = updates.iter().map(seconds).max().unwrap_or(0);
    // Newest first; a group is chapters of one title next to each other in the feed.
    let mut groups: Vec<Vec<&Update>> = Vec::new();
    for update in updates {
        match groups.last_mut() {
            Some(group) if grouped && group[0].manga.id == update.manga.id => group.push(update),
            _ => groups.push(vec![update]),
        }
    }
    let mut out = format!(
        "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<feed xmlns=\"http://www.w3.org/2005/Atom\">\n<title>{}</title>\n<id>urn:mangarove:{}</id>\n<updated>{}</updated>\n<link rel=\"alternate\" href=\"{}/updates\"/>\n<generator>Mangarove</generator>\n",
        escape(title),
        escape(&title.to_lowercase().replace(' ', "-")),
        rfc3339(newest),
        escape(site)
    );
    for group in groups {
        let first = group[group.len() - 1]; // oldest of the group: the one to read first
        let manga = &first.manga;
        let names: Vec<&str> = group.iter().rev().map(|u| u.name.as_str()).collect();
        // Feed readers have no reader language to go by, so the words of a feed stay in English.
        let heading = if group.len() == 1 {
            format!("{}: {}", manga.title, first.name)
        } else {
            format!("{}: {} chapters, {} to {}", manga.title, group.len(), names[0], names[names.len() - 1])
        }; // not text
        let id = if group.len() == 1 {
            format!("urn:mangarove:chapter:{}", first.id)
        } else {
            format!("urn:mangarove:chapters:{}-{}", first.id, group[0].id)
        };
        out += &format!(
            "<entry>\n<id>{id}</id>\n<title>{}</title>\n<updated>{}</updated>\n<author><name>{}</name></author>\n<link rel=\"alternate\" href=\"{site}/r/{}\"/>\n<link rel=\"related\" href=\"{site}/m/{}\"/>\n<content type=\"html\">{}</content>\n</entry>\n",
            escape(&heading),
            rfc3339(seconds(group[0])),
            escape(&manga.title),
            first.id,
            manga.id,
            escape(&format!(
                "<p><img src=\"{covers}/{}\" alt=\"\" width=\"160\"></p><p><a href=\"{site}/r/{}\">{}</a> of <a href=\"{site}/m/{}\">{}</a></p>",
                manga.id,
                first.id,
                escape(&names.join(", ")),
                manga.id,
                escape(&manga.title)
            )),
            site = escape(site),
        );
    }
    out += "</feed>\n";
    (out, newest)
}

/// Updates of titles in one category.
pub fn in_category(updates: Vec<Update>, cards: &[Card], category: i64) -> Vec<Update> {
    updates.into_iter().filter(|u| cards.iter().any(|c| c.id == u.manga.id && c.is_in(category))).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::suwayomi::UpdateManga;

    fn update(id: i64, manga: i64, title: &str, at: i64) -> Update {
        Update {
            id,
            name: format!("Chapter {id}"),
            fetched_at: at.to_string(),
            is_read: false,
            last_page_read: 0,
            manga: UpdateManga { id: manga, title: title.into(), in_library_at: "0".into() },
            chapter_number: 1.0,
            scanlator: None,
        }
    }

    #[test]
    fn escapes_titles_and_keeps_ids() {
        let (xml, newest) = atom(
            "New chapters",
            &[update(2, 1, "Fish & <Chips> \"Deluxe\"", 200), update(1, 1, "Fish & <Chips> \"Deluxe\"", 100)],
            "https://x",
            "https://x/feed/k/cover",
            false,
        );
        assert_eq!(newest, 200);
        assert!(xml.contains("Fish &amp; &lt;Chips&gt; &quot;Deluxe&quot;: Chapter 2"));
        assert!(xml.contains("<id>urn:mangarove:chapter:1</id>") && xml.contains("<id>urn:mangarove:chapter:2</id>"));
        assert!(!xml.contains("<Chips>"));
    }

    #[test]
    fn groups_chapters_of_one_title_that_came_together() {
        let list = [update(3, 1, "A", 300), update(2, 1, "A", 300), update(1, 2, "B", 100)];
        let (xml, _) = atom("New", &list, "https://x", "c", true);
        assert_eq!(xml.matches("<entry>").count(), 2);
        assert!(xml.contains("A: 2 chapters, Chapter 2 to Chapter 3") && xml.contains("urn:mangarove:chapters:2-3"));
    }

    #[test]
    fn a_key_is_compared_whole() {
        let file = std::env::temp_dir().join(format!("feed-key-{}", std::process::id()));
        let keys = Key::new(file.clone());
        assert!(!keys.opens(""));
        let key = keys.renew().unwrap();
        // The same length with the last character changed (a fixed "0" would match a key ending in 0).
        let changed = format!("{}{}", &key[..63], if key.ends_with('0') { '1' } else { '0' });
        assert!(keys.opens(&key) && !keys.opens(&key[..63]) && !keys.opens(&changed));
        let again = keys.renew().unwrap();
        assert!(!keys.opens(&key) && keys.opens(&again));
        keys.remove();
        assert!(!keys.opens(&again));
        let _ = std::fs::remove_file(file);
    }
}

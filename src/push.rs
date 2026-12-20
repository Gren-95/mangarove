//! Notifications through the push service of the browser's maker (Web Push, RFC 8030 and 8292).
//!
//! A push carries no message at all. When one arrives, the installed app asks Mangarove what is
//! new, over its own connection, so the push service, and anyone recording the traffic, only
//! learns that there is news. The one thing that uses elliptic curves is the signature that
//! proves the push comes from this server (VAPID, ES256 on P-256), which every push service
//! requires; with no message there is nothing for a weakened curve to reveal.
use crate::locked::Locked;
use crate::suwayomi::{Res, Update};
use aws_lc_rs::rand::SystemRandom;
use aws_lc_rs::signature::{EcdsaKeyPair, KeyPair, ECDSA_P256_SHA256_FIXED_SIGNING};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::Duration;

/// Push services of the browsers' makers. A device can only name one of these, so the server
/// never sends requests anywhere else.
const SERVICES: &[&str] = &["fcm.googleapis.com", "updates.push.services.mozilla.com", ".push.apple.com", ".notify.windows.com"];

/// How long a push service keeps a push for a device that is off.
const KEEP_FOR: u32 = 24 * 3600;

/// Most devices kept.
pub const MOST_DEVICES: usize = 20;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Device {
    pub endpoint: String,
    /// Browser and system, from the browser that switched it on.
    pub name: String,
    pub added: i64,
}

impl Device {
    /// A short name for the page: the address itself works like a password.
    pub fn id(&self) -> String {
        use sha2::{Digest, Sha256};
        Sha256::digest(self.endpoint.as_bytes())[..6].iter().map(|b| format!("{b:02x}")).collect()
    }
}

/// What the app shows when a push arrives.
#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Note {
    pub title: String,
    pub body: String,
    /// A path on this site.
    pub url: String,
    /// New chapters, for the number on the app's icon.
    pub count: usize,
}

impl Default for Note {
    fn default() -> Self {
        Note { title: tr!("message-push-new-chapters"), body: String::new(), url: "/updates".into(), count: 0 }
    }
}

pub struct Push {
    key: Option<EcdsaKeyPair>,
    file: PathBuf,
    devices: Mutex<Vec<Device>>,
    latest: Mutex<Option<Note>>,
    http: reqwest::Client,
    /// Address beginnings allowed besides the push services (`PUSH_ENDPOINTS`, for tests).
    extra: Vec<String>,
    /// Who sends, as push services ask: this site's address.
    subject: String,
}

impl Push {
    /// Reads the key from `key_file`, or makes one, and the devices from `file`.
    pub fn new(key_file: PathBuf, file: PathBuf, public_url: &str, extra: &str) -> Self {
        let key = std::fs::read(&key_file)
            .ok()
            .and_then(|bytes| EcdsaKeyPair::from_pkcs8(&ECDSA_P256_SHA256_FIXED_SIGNING, &bytes).ok())
            .or_else(|| {
                let made = EcdsaKeyPair::generate_pkcs8(&ECDSA_P256_SHA256_FIXED_SIGNING, &SystemRandom::new()).ok()?;
                crate::store::write_bytes(&key_file, made.as_ref()).map_err(|e| eprintln!("push key: {e}")).ok()?;
                use std::os::unix::fs::PermissionsExt;
                let _ = std::fs::set_permissions(&key_file, std::fs::Permissions::from_mode(0o600));
                EcdsaKeyPair::from_pkcs8(&ECDSA_P256_SHA256_FIXED_SIGNING, made.as_ref()).ok()
            });
        let devices: Vec<Device> = crate::store::read(&file, &crate::store::PLAIN);
        let subject = if public_url.starts_with("https://") {
            public_url.trim_end_matches('/').to_string()
        } else {
            "https://github.com/Gren-95/mangarove".into()
        };
        let http =
            crate::http_client(reqwest::Client::builder().timeout(Duration::from_secs(15)).redirect(reqwest::redirect::Policy::none()));
        let extra = extra.split(',').map(str::trim).filter(|e| !e.is_empty()).map(String::from).collect();
        Self { key, file, devices: Mutex::new(devices), latest: Mutex::new(None), http, extra, subject }
    }

    /// The public key, for the browser to subscribe with; None when no key could be made.
    pub fn public_key(&self) -> Option<String> {
        self.key.as_ref().map(|k| base64url(k.public_key().as_ref()))
    }

    pub fn devices(&self) -> Vec<Device> {
        self.devices.locked().clone()
    }

    pub fn has_devices(&self) -> bool {
        self.key.is_some() && !self.devices.locked().is_empty()
    }

    /// Whether a device may use this address: only a push service.
    pub fn is_allowed(&self, endpoint: &str) -> bool {
        // Read as the HTTP client will read it: a backslash, for one, counts as a slash.
        let Ok(url) = reqwest::Url::parse(endpoint) else { return false };
        if !url.username().is_empty() || url.password().is_some() {
            return false;
        }
        if self.extra.iter().any(|start| url.as_str().starts_with(start.as_str())) {
            return true;
        }
        let host = url.host_str().unwrap_or("");
        url.scheme() == "https"
            && url.port().is_none()
            && SERVICES.iter().any(|s| if s.starts_with('.') { host.ends_with(s) } else { host == *s })
    }

    /// Adds a device, or names it again when it is known.
    pub fn add(&self, endpoint: &str, name: &str, now: i64) -> Res<()> {
        if !self.is_allowed(endpoint) || endpoint.len() > 1000 {
            return Err(tr!("automation-push-unknown"));
        }
        let mut devices = self.devices.locked();
        devices.retain(|d| d.endpoint != endpoint);
        devices.insert(0, Device { endpoint: endpoint.into(), name: name.chars().take(60).collect(), added: now });
        devices.truncate(MOST_DEVICES);
        crate::store::write(&self.file, &*devices)
    }

    /// Removes a device by its address or its short name.
    pub fn remove(&self, which: &str) -> Res<()> {
        let mut devices = self.devices.locked();
        devices.retain(|d| d.endpoint != which && d.id() != which);
        crate::store::write(&self.file, &*devices)
    }

    /// What the last push was about.
    pub fn latest(&self) -> Note {
        self.latest.locked().clone().unwrap_or_default()
    }

    /// The signed token that lets a push service accept a push for twelve hours.
    fn token(&self, endpoint: &str, now: i64) -> Option<String> {
        let key = self.key.as_ref()?;
        let audience: String = {
            let (scheme, rest) = endpoint.split_once("://")?;
            format!("{scheme}://{}", rest.split('/').next()?)
        };
        let header = base64url(br#"{"typ":"JWT","alg":"ES256"}"#);
        let claims = base64url(serde_json::json!({ "aud": audience, "exp": now + 12 * 3600, "sub": self.subject }).to_string().as_bytes());
        let signed = format!("{header}.{claims}");
        let signature = key.sign(&SystemRandom::new(), signed.as_bytes()).ok()?;
        Some(format!("{signed}.{}", base64url(signature.as_ref())))
    }

    /// Tells every device, or the one given, that there is news. Devices the push service no
    /// longer knows are forgotten. Returns how many devices accepted.
    pub async fn send(&self, note: Note, only: Option<&str>, now: i64) -> Res<usize> {
        let (Some(public), true) = (self.public_key(), self.key.is_some()) else { return Err("No push key".into()) };
        *self.latest.locked() = Some(note);
        let devices: Vec<Device> = self.devices().into_iter().filter(|d| only.is_none_or(|o| d.endpoint == o || d.id() == o)).collect();
        let (mut accepted, mut gone, mut failures) = (0, Vec::new(), Vec::new());
        for device in devices {
            let Some(token) = self.token(&device.endpoint, now) else { continue };
            let reply = self
                .http
                .post(&device.endpoint)
                .header("authorization", format!("vapid t={token}, k={public}"))
                .header("ttl", KEEP_FOR.to_string())
                .header("urgency", "normal")
                .header("content-length", "0")
                .send()
                .await;
            match reply.map(|r| r.status().as_u16()) {
                Ok(200..=299) => accepted += 1,
                Ok(404 | 410) => gone.push(device.endpoint),
                Ok(status) => failures.push(format!("{} answered {status}", device.name)),
                // Without the address: it works like a password.
                Err(e) => failures.push(format!("{}: {}", device.name, e.without_url())),
            }
        }
        if !gone.is_empty() {
            let mut devices = self.devices.locked();
            devices.retain(|d| !gone.contains(&d.endpoint));
            crate::store::write(&self.file, &*devices)?;
        }
        if !failures.is_empty() {
            eprintln!("push: {}", failures.join("; "));
        }
        if accepted == 0 && !failures.is_empty() {
            Err(failures.join("; "))
        } else {
            Ok(accepted)
        }
    }
}

/// One notification for one check. Titles in `unnamed` are only counted.
pub fn note(titles: &[Vec<Update>], unnamed: &HashSet<i64>) -> Note {
    let count: usize = titles.iter().map(Vec::len).sum();
    let named: Vec<&Vec<Update>> = titles.iter().filter(|t| !unnamed.contains(&t[0].manga.id)).collect();
    let chapters = |n: usize| tr!("message-new-chapters-count", count = n);
    match (titles, named.as_slice()) {
        ([one], [_]) => Note {
            title: one[0].manga.title.clone(),
            body: if one.len() == 1 { one[0].name.clone() } else { chapters(one.len()) },
            url: format!("/m/{}", one[0].manga.id),
            count,
        },
        _ => {
            let mut names: Vec<&str> = named.iter().take(3).map(|t| t[0].manga.title.as_str()).collect();
            let rest = titles.len() - names.len();
            let body = match (names.len(), rest) {
                (0, _) => tr!("message-push-private"),
                (_, 0) => {
                    let last = names.pop().unwrap_or_default();
                    if names.is_empty() {
                        last.to_string()
                    } else {
                        tr!("message-push-and", titles = names.join(", "), last = last)
                    }
                }
                (_, rest) => tr!("message-push-and-more", titles = names.join(", "), count = rest),
            };
            Note { title: chapters(count), body, url: "/updates".into(), count }
        }
    }
}

/// The browser and system of a device, from what it calls itself.
pub fn device_name(agent: &str) -> String {
    let browser = if agent.contains("Edg/") {
        "Edge"
    } else if agent.contains("Firefox/") || agent.contains("FxiOS") {
        "Firefox"
    } else if agent.contains("Chrome/") || agent.contains("CriOS") {
        "Chrome"
    } else if agent.contains("Safari/") {
        "Safari"
    } else {
        ""
    };
    let system = if agent.contains("iPhone") {
        "iPhone"
    } else if agent.contains("iPad") {
        "iPad"
    } else if agent.contains("Android") {
        "Android"
    } else if agent.contains("Windows") {
        "Windows"
    } else if agent.contains("Mac OS") {
        "Mac"
    } else if agent.contains("CrOS") {
        "ChromeOS"
    } else if agent.contains("Linux") {
        "Linux"
    } else {
        ""
    };
    let browser = if browser.is_empty() { tr!("automation-push-device-unknown") } else { browser.to_string() };
    if system.is_empty() {
        browser
    } else {
        tr!("automation-push-device", browser = browser, system = system)
    }
}

/// Base64 for addresses, without padding (RFC 4648, section 5).
pub fn base64url(bytes: &[u8]) -> String {
    const ABC: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    let mut out = String::with_capacity(bytes.len() * 4 / 3 + 3);
    for chunk in bytes.chunks(3) {
        let n = chunk.iter().enumerate().fold(0u32, |n, (i, b)| n | (*b as u32) << (16 - 8 * i));
        for i in 0..=chunk.len() {
            out.push(ABC[(n >> (18 - 6 * i) & 63) as usize] as char);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::suwayomi::UpdateManga;

    fn push(dir: &std::path::Path) -> Push {
        Push::new(dir.join("push-key"), dir.join("push.json"), "https://reader.example/", "http://127.0.0.1:9/push/")
    }

    fn temp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("mangarove-push-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn decode(text: &str) -> Vec<u8> {
        let value =
            |c: u8| b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_".iter().position(|x| *x == c).unwrap() as u32;
        let mut out = Vec::new();
        for chunk in text.as_bytes().chunks(4) {
            let n = chunk.iter().enumerate().fold(0, |n, (i, c)| n | value(*c) << (18 - 6 * i));
            out.extend((0..chunk.len() - 1).map(|i| (n >> (16 - 8 * i)) as u8));
        }
        out
    }

    #[test]
    fn base64url_has_no_padding() {
        assert_eq!(base64url(b"f"), "Zg");
        assert_eq!(base64url(b"fo"), "Zm8");
        assert_eq!(base64url(b"foo"), "Zm9v");
        assert_eq!(base64url(&[0xfb, 0xff]), "-_8");
        assert_eq!(decode("-_8"), [0xfb, 0xff]);
    }

    #[test]
    fn the_key_is_made_once_and_kept_private() {
        let dir = temp("key");
        let first = push(&dir).public_key().unwrap();
        assert_eq!(decode(&first).len(), 65, "an uncompressed P-256 point");
        assert_eq!(push(&dir).public_key().unwrap(), first);
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(std::fs::metadata(dir.join("push-key")).unwrap().permissions().mode() & 0o777, 0o600);
    }

    #[test]
    fn the_token_is_signed_with_that_key_for_that_service() {
        let dir = temp("token");
        let push = push(&dir);
        let token = push.token("https://fcm.googleapis.com/fcm/send/abc", 1_000).unwrap();
        let parts: Vec<&str> = token.split('.').collect();
        let claims: serde_json::Value = serde_json::from_slice(&decode(parts[1])).unwrap();
        assert_eq!(
            claims,
            serde_json::json!({ "aud": "https://fcm.googleapis.com", "exp": 1_000 + 43_200, "sub": "https://reader.example" })
        );
        let key = aws_lc_rs::signature::UnparsedPublicKey::new(
            &aws_lc_rs::signature::ECDSA_P256_SHA256_FIXED,
            decode(&push.public_key().unwrap()),
        );
        assert!(key.verify(format!("{}.{}", parts[0], parts[1]).as_bytes(), &decode(parts[2])).is_ok());
        assert!(key.verify(b"something else", &decode(parts[2])).is_err());
    }

    #[test]
    fn devices_may_only_name_push_services() {
        let dir = temp("allowed");
        let push = push(&dir);
        for good in [
            "https://fcm.googleapis.com/fcm/send/x",
            "https://updates.push.services.mozilla.com/wpush/v2/x",
            "https://web.push.apple.com/x",
            "https://wns2-db5p.notify.windows.com/w/?token=x",
            "http://127.0.0.1:9/push/a",
        ] {
            assert!(push.is_allowed(good), "{good}");
        }
        for bad in [
            "http://fcm.googleapis.com/x",
            "https://evil.example/x",
            "https://fcm.googleapis.com.evil.example/x",
            "https://user@fcm.googleapis.com/x",
            "https://fcm.googleapis.com:8443/x",
            "https://push.apple.com.evil/x",
            "http://127.0.0.1:10/push/a",
            "http://192.168.1.1/",
            "https://evil.com\\x.push.apple.com/a",
            "https://169.254.169.254\\.push.apple.com/",
            "http://127.0.0.1:9\\@x/push/a",
        ] {
            assert!(!push.is_allowed(bad), "{bad}");
        }
        assert!(push.add("https://evil.example/x", "Chrome", 1).is_err());
    }

    #[test]
    fn devices_are_kept_and_removed() {
        let dir = temp("devices");
        let push = push(&dir);
        push.add("http://127.0.0.1:9/push/a", "Chrome on Android", 1).unwrap();
        push.add("http://127.0.0.1:9/push/b", "Firefox on Linux", 2).unwrap();
        push.add("http://127.0.0.1:9/push/a", "Chrome on Android", 3).unwrap();
        let again = super::Push::new(dir.join("push-key"), dir.join("push.json"), "", "");
        assert_eq!(
            again.devices().iter().map(|d| (d.name.as_str(), d.added)).collect::<Vec<_>>(),
            [("Chrome on Android", 3), ("Firefox on Linux", 2)]
        );
        let id = again.devices()[1].id();
        again.remove(&id).unwrap();
        assert_eq!(again.devices().len(), 1);
    }

    fn update(id: i64, manga: i64, title: &str) -> Update {
        Update {
            id,
            name: format!("Chapter {}", id % 100),
            fetched_at: String::new(),
            is_read: false,
            last_page_read: 0,
            manga: UpdateManga { id: manga, title: title.into(), in_library_at: "0".into() },
            chapter_number: (id % 100) as f64,
            scanlator: None,
        }
    }

    #[test]
    fn one_notification_per_check() {
        let none = HashSet::new();
        let one = note(&[vec![update(101, 1, "Blue Box")]], &none);
        assert_eq!(one, Note { title: "Blue Box".into(), body: "Chapter 1".into(), url: "/m/1".into(), count: 1 });
        let more = note(&[vec![update(101, 1, "Blue Box"), update(102, 1, "Blue Box")]], &none);
        assert_eq!((more.body.as_str(), more.url.as_str()), ("2 new chapters", "/m/1"));
        let titles = [vec![update(101, 1, "A")], vec![update(201, 2, "B"), update(202, 2, "B")], vec![update(301, 3, "C")]];
        assert_eq!(
            note(&titles, &none),
            Note { title: "4 new chapters".into(), body: "A, B and C".into(), url: "/updates".into(), count: 4 }
        );
        let five: Vec<Vec<Update>> = (1..=5).map(|i| vec![update(i * 100 + 1, i, &format!("T{i}"))]).collect();
        assert_eq!(note(&five, &none).body, "T1, T2, T3 and 2 more");
    }

    #[test]
    fn private_titles_are_not_named() {
        let hidden: HashSet<i64> = [2].into();
        assert_eq!(
            note(&[vec![update(201, 2, "Secret")]], &hidden),
            Note { title: "1 new chapter".into(), body: "In private categories".into(), url: "/updates".into(), count: 1 }
        );
        let both = note(&[vec![update(101, 1, "Open")], vec![update(201, 2, "Secret")]], &hidden);
        assert_eq!(both.body, "Open and 1 more");
        assert!(!format!("{both:?}").contains("Secret"));
    }

    #[test]
    fn devices_are_named_by_browser_and_system() {
        assert_eq!(
            device_name("Mozilla/5.0 (Linux; Android 14) AppleWebKit/537.36 Chrome/131.0 Mobile Safari/537.36"),
            "Chrome on Android"
        );
        assert_eq!(
            device_name(
                "Mozilla/5.0 (iPhone; CPU iPhone OS 18_1 like Mac OS X) AppleWebKit/605.1.15 Version/18.1 Mobile/15E148 Safari/604.1"
            ),
            "Safari on iPhone"
        );
        assert_eq!(device_name("Mozilla/5.0 (Windows NT 10.0; Win64; x64; rv:133.0) Gecko/20100101 Firefox/133.0"), "Firefox on Windows");
        assert_eq!(device_name("Mozilla/5.0 (Windows NT 10.0) AppleWebKit/537.36 Chrome/131.0 Safari/537.36 Edg/131.0"), "Edge on Windows");
    }
}

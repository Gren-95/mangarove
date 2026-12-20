//! Messages through a Telegram bot, and connecting one from the Automation page.
//!
//! The token gives full control over the bot: it is kept in a file only Mangarove can read, never
//! sent back to the browser (only its last four characters), and never written to the log. The
//! addresses of the Telegram API contain it, so errors are always made without them.
use crate::locked::Locked;
use crate::suwayomi::Res;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::Duration;

/// How long a code to connect works, in seconds.
const CODE_LIFE: i64 = 600;
/// Between two looks for the code.
const LOOK_EVERY: Duration = Duration::from_secs(2);

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Bot {
    token: String,
    pub chat: String,
    /// The bot's user name, without @.
    pub bot: String,
    /// The person or group the messages go to.
    pub chat_name: String,
}

impl Bot {
    pub fn token_end(&self) -> String {
        tail(&self.token)
    }
}

fn tail(token: &str) -> String {
    token.chars().rev().take(4).collect::<Vec<_>>().into_iter().rev().collect()
}

/// A connection being made: the bot is known, its chat not yet.
#[derive(Clone, Debug)]
struct Connecting {
    token: String,
    bot: String,
    code: String,
    until: i64,
    /// Why it cannot work, when that turned out.
    problem: Option<String>,
}

/// What the page shows.
#[derive(Serialize, Debug, PartialEq)]
#[serde(tag = "state", rename_all = "lowercase")]
pub enum State {
    /// From TELEGRAM_BOT_TOKEN and TELEGRAM_CHAT_ID: the page cannot change it.
    Server,
    Connected {
        bot: String,
        chat: String,
        token_end: String,
    },
    Connecting {
        bot: String,
        link: String,
        code: String,
        problem: Option<String>,
    },
    None,
}

pub struct Telegram {
    http: reqwest::Client,
    /// The Telegram API; another address only in tests.
    api: String,
    file: PathBuf,
    from_server: bool,
    bot: Mutex<Option<Bot>>,
    connecting: Mutex<Option<Connecting>>,
    /// Why the last message was refused for good, if it was.
    refused: Mutex<Option<String>>,
}

#[derive(Serialize, Deserialize, Default)]
#[serde(default)]
struct Saved {
    version: u64,
    bot: Option<Bot>,
}

fn now() -> i64 {
    jiff::Timestamp::now().as_second()
}

/// A reqwest error without the address, which holds the token.
fn plain(error: reqwest::Error) -> String {
    if error.is_timeout() {
        "Telegram did not answer in time".into()
    } else {
        format!("Telegram did not answer: {}", error.without_url()) // not text
    }
}

impl Telegram {
    /// `token` and `chat` from the environment win over a saved connection.
    pub fn new(file: PathBuf, api: String, token: String, chat: String) -> Self {
        let from_server = !token.is_empty() && !chat.is_empty();
        let bot = if from_server {
            Some(Bot { token, chat, bot: String::new(), chat_name: String::new() })
        } else {
            crate::store::read::<Saved>(&file, &crate::store::PLAIN).bot
        };
        let http = crate::http_client(reqwest::Client::builder().timeout(Duration::from_secs(20)));
        Self {
            http,
            api: api.trim_end_matches('/').to_string(),
            file,
            from_server,
            bot: Mutex::new(bot),
            connecting: Mutex::new(None),
            refused: Mutex::new(None),
        }
    }

    pub fn is_connected(&self) -> bool {
        self.bot.locked().is_some()
    }

    pub fn refused(&self) -> Option<String> {
        self.refused.locked().clone()
    }

    pub fn state(&self) -> State {
        if self.from_server {
            return State::Server;
        }
        if let Some(bot) = self.bot.locked().as_ref() {
            return State::Connected { bot: bot.bot.clone(), chat: bot.chat_name.clone(), token_end: bot.token_end() };
        }
        match self.connecting.locked().as_ref() {
            Some(c) if c.until > now() || c.problem.is_some() => State::Connecting {
                bot: c.bot.clone(),
                link: format!("https://t.me/{}?start={}", c.bot, c.code),
                code: c.code.clone(),
                problem: c.problem.clone().or_else(|| (c.until <= now()).then(|| tr!("automation-telegram-expired"))),
            },
            Some(_) => State::Connecting {
                bot: String::new(),
                link: String::new(),
                code: String::new(),
                problem: Some(tr!("automation-telegram-expired")),
            },
            None => State::None,
        }
    }

    async fn call(&self, token: &str, method: &str, body: Value) -> Res<Value> {
        let reply = self.http.post(format!("{}/bot{token}/{method}", self.api)).json(&body).send().await.map_err(plain)?;
        let status = reply.status();
        let answer: Value = reply.json().await.map_err(|_| format!("Telegram answered {status}"))?;
        if answer["ok"].as_bool() == Some(true) {
            return Ok(answer["result"].clone());
        }
        let description = answer["description"].as_str().unwrap_or("no reason given").replace(token, "…");
        Err(format!("Telegram answered {}: {description}", answer["error_code"].as_i64().unwrap_or(status.as_u16().into())))
    }

    /// Checks a token and starts connecting: gives the link that opens the bot with a code.
    pub async fn start(self: &std::sync::Arc<Self>, token: &str) -> Res<State> {
        let token = token.trim();
        if self.from_server {
            return Err(tr!("automation-telegram-on-server"));
        }
        if token.is_empty() || token.len() > 200 || !token.contains(':') || token.chars().any(char::is_whitespace) {
            return Err(tr!("automation-telegram-not-token"));
        }
        let me = self.call(token, "getMe", json!({})).await.map_err(|e| {
            if e.contains("401") || e.contains("404") {
                tr!("automation-telegram-token-refused")
            } else {
                e
            }
        })?;
        let bot = me["username"].as_str().unwrap_or_default().to_string();
        // A bot that sends its messages to an address cannot be read here.
        let hook = self.call(token, "getWebhookInfo", json!({})).await.unwrap_or_default();
        let problem = hook["url"].as_str().filter(|u| !u.is_empty()).map(|_| tr!("automation-telegram-webhook"));
        let code = random_code()?;
        *self.connecting.locked() = Some(Connecting { token: token.into(), bot, code, until: now() + CODE_LIFE, problem: problem.clone() });
        if problem.is_none() {
            let telegram = self.clone();
            // What it finds is shown in the language of the page that started it.
            let language = crate::i18n::current().code;
            tokio::spawn(crate::i18n::within(language, async move { telegram.look_for_code().await }));
        }
        Ok(self.state())
    }

    /// Reads the bot's messages until the code arrives, the code expires, or it cannot work.
    async fn look_for_code(&self) {
        let mut offset = 0i64;
        loop {
            let Some(connecting) = self.connecting.locked().clone() else { return };
            if connecting.until <= now() || connecting.problem.is_some() {
                return;
            }
            match self
                .call(&connecting.token, "getUpdates", json!({ "offset": offset, "timeout": 0, "allowed_updates": ["message"] }))
                .await
            {
                Ok(updates) => {
                    for update in updates.as_array().into_iter().flatten() {
                        offset = offset.max(update["update_id"].as_i64().unwrap_or(0) + 1);
                        let message = &update["message"];
                        if has_code(message["text"].as_str().unwrap_or(""), &connecting.code) {
                            let chat = &message["chat"];
                            let name = chat["title"]
                                .as_str()
                                .or(chat["first_name"].as_str())
                                .map_or_else(|| tr!("automation-telegram-your-chat"), str::to_string);
                            let id = chat["id"].as_i64().map(|i| i.to_string()).unwrap_or_default();
                            if let Err(why) = self.finish(&connecting, &id, &name).await {
                                self.problem(why);
                            }
                            return;
                        }
                    }
                }
                Err(why) if why.contains("409") => {
                    return self.problem(tr!("automation-telegram-other-reader"));
                }
                Err(why) => eprintln!("telegram: {why}"),
            }
            tokio::time::sleep(LOOK_EVERY).await;
        }
    }

    fn problem(&self, why: String) {
        if let Some(connecting) = self.connecting.locked().as_mut() {
            connecting.problem = Some(why);
        }
    }

    /// The chat typed in by hand, for bots whose messages cannot be read here.
    pub async fn connect_chat(&self, chat: &str) -> Res<()> {
        let chat = chat.trim();
        let valid = !chat.is_empty()
            && chat.len() <= 64
            && (chat.trim_start_matches('-').chars().all(|c| c.is_ascii_digit()) || chat.starts_with('@'));
        if !valid {
            return Err(tr!("automation-telegram-not-chat"));
        }
        let connecting = self.connecting.locked().clone().ok_or_else(|| tr!("automation-telegram-token-first"))?;
        self.finish(&connecting, chat, chat).await
    }

    /// Says hello in the chat; when that arrives, the connection is kept.
    async fn finish(&self, connecting: &Connecting, chat: &str, name: &str) -> Res<()> {
        let hello = tr!("message-telegram-hello");
        self.call(&connecting.token, "sendMessage", json!({ "chat_id": chat, "text": hello }))
            .await
            .map_err(|e| tr!("automation-telegram-no-welcome", why = e))?;
        let bot = Bot { token: connecting.token.clone(), chat: chat.into(), bot: connecting.bot.clone(), chat_name: name.into() };
        crate::store::write(&self.file, &Saved { version: 0, bot: Some(bot.clone()) })?;
        keep_private(&self.file);
        *self.bot.locked() = Some(bot);
        *self.connecting.locked() = None;
        *self.refused.locked() = None;
        Ok(())
    }

    pub fn disconnect(&self) -> Res<()> {
        if self.from_server {
            return Err(tr!("automation-telegram-on-server"));
        }
        let _ = std::fs::remove_file(&self.file);
        *self.bot.locked() = None;
        *self.connecting.locked() = None;
        *self.refused.locked() = None;
        Ok(())
    }

    /// Sends a message. A refusal for good (blocked bot, replaced token) is kept for the page.
    pub async fn send(&self, text: &str) -> Res<()> {
        let bot = self.bot.locked().clone().ok_or("Telegram is not set up")?;
        let body = json!({ "chat_id": bot.chat, "text": text, "parse_mode": "HTML", "disable_web_page_preview": true });
        let result = self.call(&bot.token, "sendMessage", body).await;
        match &result {
            Ok(_) => *self.refused.locked() = None,
            Err(why) if why.contains(" 401") || why.contains(" 403") || why.contains("chat not found") => {
                *self.refused.locked() = Some(why.clone());
            }
            Err(_) => {}
        }
        result.map(drop)
    }
}

/// "/start CODE", "/start@bot CODE" or the code alone, as typed in a group.
fn has_code(text: &str, code: &str) -> bool {
    text.split_whitespace().any(|word| word == code) && (text.starts_with("/start") || text.trim() == code)
}

fn random_code() -> Res<String> {
    let mut bytes = [0u8; 8];
    use std::io::Read;
    std::fs::File::open("/dev/urandom").and_then(|mut f| f.read_exact(&mut bytes)).map_err(|e| e.to_string())?;
    Ok(crate::privacy::hex(&bytes))
}

fn keep_private(file: &std::path::Path) {
    use std::os::unix::fs::PermissionsExt;
    if let Err(e) = std::fs::set_permissions(file, std::fs::Permissions::from_mode(0o600)) {
        eprintln!("telegram: {e}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_right_code_counts() {
        assert!(has_code("/start abc123", "abc123"));
        assert!(has_code("/start@mangarove_bot abc123", "abc123"));
        assert!(has_code("abc123", "abc123"));
        assert!(!has_code("/start abc124", "abc123"));
        assert!(!has_code("hello abc123", "abc123"));
        assert_eq!(tail("123:ABCDEFwxyz"), "wxyz");
    }

    fn telegram(api: &str) -> Telegram {
        Telegram::new(
            std::env::temp_dir().join(format!("mangarove-telegram-{}.json", std::process::id())),
            api.into(),
            String::new(),
            String::new(),
        )
    }

    #[test]
    fn an_expired_code_says_so() {
        let telegram = telegram("http://127.0.0.1:9");
        *telegram.connecting.locked() =
            Some(Connecting { token: "1:x".into(), bot: "b".into(), code: "c".into(), until: now() - 1, problem: None });
        match telegram.state() {
            State::Connecting { problem: Some(why), .. } => assert!(why.contains("expired")),
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn settings_on_the_server_win_and_cannot_be_changed() {
        let telegram = Telegram::new(
            std::env::temp_dir().join("mangarove-telegram-server.json"),
            "http://127.0.0.1:9".into(),
            "1:abc".into(),
            "42".into(),
        );
        assert_eq!(telegram.state(), State::Server);
        assert!(telegram.is_connected() && telegram.disconnect().is_err());
    }

    #[tokio::test]
    async fn the_token_never_shows_up_in_errors() {
        use axum::{routing::post, Json, Router};
        let app = Router::new().route(
            "/{*rest}",
            post(|| async {
                (
                    axum::http::StatusCode::BAD_REQUEST,
                    Json(json!({ "ok": false, "error_code": 400, "description": "Bad Request: token 987:SECRETsecret is odd" })),
                )
            }),
        );
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let base = format!("http://{}", listener.local_addr().unwrap());
        tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
        let answered = telegram(&base).call("987:SECRETsecret", "getMe", json!({})).await.unwrap_err();
        assert!(answered.contains("400") && !answered.contains("SECRET"), "{answered}");
        let unreachable = telegram("http://127.0.0.1:9").call("987:SECRETsecret", "getMe", json!({})).await.unwrap_err();
        assert!(!unreachable.contains("SECRET"), "{unreachable}");
    }
}

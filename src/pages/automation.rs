//! Work the server does by itself: its settings page.
use crate::app::*;
use crate::ui::*;
use crate::automation;
use crate::suwayomi::*;
use axum::{
    extract::State,
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response, Redirect},
    routing::{get, post},
    Json, Router,
};
use maud::{html, Html};
use crate::automation::{Config, AHEAD_CHOICES};
use std::sync::Arc;

pub fn routes() -> Router<Arc<App>> {
    Router::new()
        .route("/automation", get(automation_page))
        .route("/api/automation", post(configure_automation))
        .route("/api/automation/test", post(test_message))
        .route("/api/webhooks", post(change_webhooks))
        .route("/api/telegram", get(telegram_state).post(change_telegram))
        .route("/api/library-scan", post(scan_libraries))
}

#[derive(serde::Deserialize)]
#[serde(tag = "op", rename_all = "lowercase")]
pub enum TelegramChange {
    /// A bot's token: checked, then a code to connect a chat.
    Token { token: String },
    /// The chat typed in, for bots whose messages Mangarove cannot read.
    Chat { chat: String },
    Disconnect,
}

pub async fn telegram_state(State(app): Shared) -> Response {
    Json(app.automation.telegram.state()).into_response()
}

pub async fn change_telegram(State(app): Shared, headers: HeaderMap, Json(change): Json<TelegramChange>) -> Response {
    if !is_own_request(&headers) {
        return StatusCode::BAD_REQUEST.into_response();
    }
    let telegram = &app.automation.telegram;
    let result = match change {
        TelegramChange::Token { token } => telegram.start(&token).await.map(drop),
        TelegramChange::Chat { chat } => telegram.connect_chat(&chat).await,
        TelegramChange::Disconnect => telegram.disconnect(),
    };
    // The reasons never hold the token.
    match result {
        Ok(()) => Json(telegram.state()).into_response(),
        Err(why) => (StatusCode::UNPROCESSABLE_ENTITY, why).into_response(),
    }
}

#[derive(serde::Deserialize)]
#[serde(tag = "op", rename_all = "lowercase")]
pub enum WebhookChange {
    Add { url: String, format: crate::webhooks::Format, events: Vec<String>, #[serde(default)] categories: Vec<i64> },
    Remove { id: String },
    Test { id: String },
    On { id: String },
}

pub async fn change_webhooks(State(app): Shared, headers: HeaderMap, Json(change): Json<WebhookChange>) -> Response {
    if !is_own_request(&headers) {
        return StatusCode::BAD_REQUEST.into_response();
    }
    let result = match change {
        WebhookChange::Add { url, format, events, categories } => app.webhooks.add(&url, format, events, categories).map(drop),
        WebhookChange::Remove { id } => app.webhooks.remove(&id),
        WebhookChange::On { id } => app.webhooks.turn_on(&id),
        WebhookChange::Test { id } => {
            let context = app.webhook_context(app.automation.config().await.private_names).await;
            app.webhooks.test(&id, &context).await
        }
    };
    // Says why, so the page can show it: nothing here holds a secret.
    match result {
        Ok(()) => StatusCode::NO_CONTENT.into_response(),
        Err(why) => (StatusCode::UNPROCESSABLE_ENTITY, why).into_response(),
    }
}

/// The old address of the automation page.
pub async fn automation_page() -> Redirect {
    Redirect::permanent("/settings#automation")
}

pub async fn configure_automation(State(app): Shared, headers: HeaderMap, Json(config): Json<automation::Config>) -> Response {
    if !is_own_request(&headers) || !config.is_valid() {
        return StatusCode::BAD_REQUEST.into_response();
    }
    let notes_change = config.notes != app.automation.config().await.notes;
    let result = app.automation.configure(config).await;
    if notes_change {
        app.forget(); // unread counts follow the rule for notes between chapters
    }
    outcome(result)
}

pub async fn test_message(State(app): Shared, headers: HeaderMap) -> Response {
    if !is_own_request(&headers) {
        return StatusCode::BAD_REQUEST.into_response();
    }
    outcome(app.automation.send("Mangarove can reach you here. New chapters will be listed in this chat.").await)
}

/// What the server does by itself. Saved as soon as something changes, by web/app.js.
/// Komga and Kavita asked to scan now, from Settings.
async fn scan_libraries(State(app): Shared, headers: HeaderMap) -> Response {
    if !is_own_request(&headers) || app.scanners.servers.is_empty() {
        return StatusCode::BAD_REQUEST.into_response();
    }
    app.scanners.scan().await;
    StatusCode::NO_CONTENT.into_response()
}

/// "3 minutes ago", for when a scan was asked for.
fn ago(at: i64) -> String {
    match (jiff::Timestamp::now().as_second() - at).max(0) {
        s if s < 60 => "just now".into(),
        s if s < 3600 => format!("{} min ago", s / 60),
        s if s < 86400 => format!("{} h ago", s / 3600),
        s => format!("{} days ago", s / 86400),
    }
}

/// Komga and Kavita, set on the server: whether they are, and how the last scan went.
fn scanners_part(scanners: &crate::scanners::Scanners, config: &Config) -> Html {
    html! {
        h2 class="mt-10 border-b border-line pb-2 font-bold" { "Komga and Kavita" }
        div class="mt-4" data-unit {
            h3 class="setting-legend" { (icon!("arrow-repeat")) "Scan after downloads" }
            @if scanners.servers.is_empty() {
                p class="mt-1 text-sm text-muted" {
                    "When Komga or Kavita reads Suwayomi's downloads too, Mangarove can ask it to scan as soon as chapters are downloaded or deleted. "
                    "Set it up on the server: "
                    a class="underline hover:text-fg" href={ (REPOSITORY) "/blob/main/docs/komga-kavita.md" } target="_blank" rel="noopener noreferrer" { "Komga and Kavita" } "."
                }
            } @else {
                ul id="scanners" class="mt-1 text-sm" {
                    @for server in &scanners.servers {
                        li class="py-1" {
                            span class="font-medium" { (server.kind.name()) }
                            @if !server.only.is_empty() { span class="text-muted" { ", " (server.only.join(", ")) } }
                            span class="text-muted" { ": " }
                            @match scanners.last(server) {
                                None => span class="text-muted" { "scans after the next downloads." },
                                Some((at, Ok(()))) => span class="text-muted" { "last scan asked for " (ago(at)) "." },
                                Some((at, Err(cause))) => span class="text-highlight" role="alert" { (cause) " (" (ago(at)) ")." },
                            }
                        }
                    }
                }
                button type="button" class={ (BUTTON) " -ml-3" } id="scan-now" { (icon!("arrow-repeat")) "Scan now" }
            }
        }
        @if !scanners.servers.is_empty() {
            fieldset class="mt-6" {
                legend class="setting-legend" { (icon!("check2-all")) "Mark chapters read there too" }
                div class="choices" {
                    label { input type="radio" name="read_sync" value="" autocomplete="off" checked[!config.read_sync]; span { "Off" } }
                    label { input type="radio" name="read_sync" value="1" autocomplete="off" checked[config.read_sync]; span { "On" } }
                }
                @if config.read_sync {
                    ul id="read-sync" class="mt-2 text-sm" {
                        @for server in &scanners.servers {
                            @let waiting = scanners.waiting(server);
                            li class="py-1" {
                                span class="font-medium" { (server.kind.name()) }
                                span class="text-muted" { ": " }
                                @match scanners.marked(server) {
                                    None => span class="text-muted" { "nothing sent yet." },
                                    Some((at, Ok(_))) => span class="text-muted" { "last sent " (ago(at)) "." },
                                    Some((at, Err(cause))) => span class="text-highlight" role="alert" { (cause) " (" (ago(at)) ")." },
                                }
                                @if waiting > 0 {
                                    span class="text-muted" { " " (waiting) (if waiting == 1 { " chapter waits." } else { " chapters wait." }) }
                                }
                            }
                        }
                    }
                }
                details class="setting-help" { summary { (icon!("info-circle")) "More about this" } p {
                    "A chapter you read in Mangarove is marked read in Komga and Kavita as well. They are found by their files, so only chapters downloaded as CBZ count. "
                    "One that a server does not show yet waits for its next scan, a week at most, and nothing is lost while a server is away. "
                    "Reading in Komga or Kavita does not change Mangarove."
                } }
            }
        }
    }
}

pub fn automation_settings(config: &Config, categories: &[Category], telegram: &crate::telegram::Telegram, push: &crate::push::Push, hooks: &[crate::webhooks::Hook], privacy: &crate::privacy::Privacy, scanners: &crate::scanners::Scanners) -> Html {
    use crate::telegram::State as Bot;
    // Private categories stay out of sight here too; chosen ones are kept as they are.
    let shown: Vec<Category> = privacy.categories(categories.to_vec());
    let categories = shown.as_slice();
    let state = telegram.state();
    let has_telegram = matches!(state, Bot::Server | Bot::Connected { .. });
    let choice = |name: &str, value: &str, label: &str, is_on: bool| {
        html! { label { input type="radio" name=(name) value=(value) autocomplete="off" checked[is_on]; span { (label) } } }
    };
    let heading = "setting-legend";
    html! {
        details id="automation" class="settings-section" {
            (section_head(icon!("lightning-charge"), "Automation"))
            p class="text-sm text-muted" { "Kept on the server, for every device: what it does by itself." }
            form id="automation-form" {
                h2 class="mt-8 border-b border-line pb-2 font-bold" { "Downloads" }
                fieldset class="mt-4" {
                    legend class=(heading) { (icon!("cloud-download")) "While reading, keep the next chapters downloaded" }
                    div class="choices" {
                        @for count in AHEAD_CHOICES {
                            (choice("ahead", &count.to_string(), &if count == 0 { "Off".into() } else { count.to_string() }, config.ahead == count))
                        }
                    }
                    p class="mt-2 text-sm text-muted" { "Works for titles in your library." }
                }
                fieldset class="mt-6" {
                    legend class=(heading) { (icon!("trash3")) "Delete those chapters after reading" }
                    div class="choices" { (choice("clean", "", "Keep", !config.clean)) (choice("clean", "1", "Delete", config.clean)) }
                    p class="mt-2 text-sm text-muted" { "Chapters you downloaded yourself or bookmarked are never deleted." }
                }
                fieldset class="mt-6" {
                    legend class=(heading) { (icon!("download")) "Download new chapters before telling about them" }
                    div class="choices" { (choice("download_new", "", "Off", !config.download_new)) (choice("download_new", "1", "On", config.download_new)) }
                    details class="setting-help" { summary { (icon!("info-circle")) "More about this" } p {
                        "New chapters in the categories chosen under New chapters, or in the whole library. A message waits up to half an hour for them, "
                        "then says which are not saved. Cleaning up after reading includes them."
                    } }
                }
                fieldset class="mt-6" {
                    legend class=(heading) { (icon!("stack")) "New chapters of one title, at most, each check" }
                    div class="choices" {
                        @for most in crate::automation::NEW_MOST_CHOICES {
                            (choice("download_new_most", &most.to_string(), &most.to_string(), config.download_new_most == most))
                        }
                    }
                    p class="mt-2 text-sm text-muted" { "So a title that was just moved does not download hundreds of chapters." }
                }
                fieldset class="mt-6" {
                    legend class=(heading) { (icon!("hdd")) "Chapters Mangarove keeps downloaded by itself, at most" }
                    div class="choices" {
                        @for limit in crate::space::LIMIT_CHOICES {
                            (choice("limit", &limit.to_string(), &if limit == 0 { "No limit".into() } else { limit.to_string() }, config.limit == limit))
                        }
                    }
                }
                fieldset class="mt-6" {
                    legend class=(heading) { (icon!("exclamation-octagon")) "When that is reached" }
                    div class="choices" {
                        (choice("at_limit", "stop", "Stop and say so", config.at_limit == crate::space::AtLimit::Stop))
                        (choice("at_limit", "oldest", "Remove the oldest read ones", config.at_limit == crate::space::AtLimit::Oldest))
                    }
                    details class="setting-help" { summary { (icon!("info-circle")) "More about this" } p { "Only its own downloads count and are removed. When the disk is nearly full it stops in any case, if it can see the disk (DOWNLOADS_DIR)." } }
                }
                h2 class="mt-10 border-b border-line pb-2 font-bold" { "Chapters" }
                fieldset class="mt-4" {
                    legend class=(heading) { (icon!("file-earmark-minus")) "Leave out notes between chapters" }
                    div class="choices" {
                        (choice("notes", "off", "Off", config.notes == crate::notes::Rule::Off))
                        (choice("notes", "notes", "Only notes", config.notes == crate::notes::Rule::Notes))
                        (choice("notes", "all", "All of them", config.notes == crate::notes::Rule::All))
                    }
                    details class="setting-help" { summary { (icon!("info-circle")) "More about this" } p {
                        "Chapters such as 45.5, and chapter 0, are often only a note: a break, a delay, a teaser. Once a later chapter is out, or the title is finished, "
                        "they stop counting as unread and are skipped when reading on. Only notes leaves out the short ones and those named as such, and keeps side stories. "
                        "Nothing is marked read, and each title can keep them."
                    } }
                }
                h2 class="mt-10 border-b border-line pb-2 font-bold" { "Sources" }
                fieldset class="mt-4" {
                    legend class=(heading) { (icon!("broadcast")) "Ask each source whether it still answers" }
                    div class="choices" {
                        @for hours in crate::status::EVERY_CHOICES {
                            (choice("source_checks", &hours.to_string(), &match hours { 0 => "Off".to_string(), 1 => "Every hour".into(), 24 => "Daily".into(), h => format!("Every {h} hours") }, config.source_checks == hours))
                        }
                    }
                    p class="mt-2 text-sm text-muted" { "One source at a time, for the first page of its popular list. The result shows as a dot next to each source." }
                }
                h2 class="mt-10 border-b border-line pb-2 font-bold" { "Other sites" }
                fieldset class="mt-4" {
                    legend class=(heading) { (icon!("globe")) "More about titles from AniList" }
                    div class="choices" { (choice("anilist", "", "Off", !config.anilist)) (choice("anilist", "1", "On", config.anilist)) }
                    details class="setting-help" { summary { (icon!("info-circle")) "More about this" } p {
                        "Shows the score, reviews and forum threads from AniList, and for a title linked there its other names, details and related titles. "
                        "Other names also help to find a title in other sources and in your library twice. "
                        "When you look a title up there, its name is sent to AniList, another company; after that only its AniList number. No account is needed."
                    } }
                }
                fieldset class="mt-4" {
                    legend class=(heading) { (icon!("broadcast")) "Newest chapters and groups from MangaUpdates" }
                    div class="choices" { (choice("mangaupdates", "", "Off", !config.mangaupdates)) (choice("mangaupdates", "1", "On", config.mangaupdates)) }
                    details class="setting-help" { summary { (icon!("info-circle")) "More about this" } p {
                        "Shows on the page of a title the newest chapter MangaUpdates knows of, so you see when your source is behind, and which groups translate it. "
                        "When you look a title up there, its name is sent to MangaUpdates, another company; after that only its MangaUpdates number, every few days. No account is needed."
                    } }
                }
                (scanners_part(scanners, config))
                h2 class="mt-10 border-b border-line pb-2 font-bold" { "New chapters" }
                    fieldset class="mt-4" {
                        legend class=(heading) { (icon!("bell")) "Tell me about new chapters" }
                        div class="choices" { (choice("notify", "", "Off", !config.notify)) (choice("notify", "1", "On", config.notify)) }
                        details class="setting-help" { summary { (icon!("info-circle")) "More about this" } p { "As notifications on the devices switched on below, and in Telegram when it is connected. One message per check, once the chapters really open." } }
                    }
                    fieldset class="mt-6" {
                        legend class=(heading) { (icon!("collection")) "Only for these categories" }
                        div class="flex flex-wrap gap-x-6" {
                            @for category in categories {
                                label class="flex min-h-11 cursor-pointer items-center gap-3 text-sm" {
                                    input type="checkbox" name="categories" value=(category.id) autocomplete="off" class="size-5 accent-brand" checked[config.categories.contains(&category.id)];
                                    (category.name)
                                }
                            }
                            @for id in config.categories.iter().filter(|id| !categories.iter().any(|c| c.id == **id)) {
                                input type="hidden" name="categories" value=(id);
                            }
                        }
                        p class="text-sm text-muted" { "Tick none to hear about the whole library." }
                    }
                    fieldset class="mt-6" {
                        legend class=(heading) { (icon!("moon")) "Do not disturb" }
                        div class="choices" { (choice("quiet", "", "Off", !config.quiet)) (choice("quiet", "1", "On", config.quiet)) }
                        @let (from, to) = config.quiet_hours();
                        div class="mt-3 flex flex-wrap items-center gap-3 text-sm" {
                            label class="flex items-center gap-2" { "From" input type="time" name="quiet_from" value=(from) required autocomplete="off" class=(FIELD); }
                            label class="flex items-center gap-2" { "to" input type="time" name="quiet_to" value=(to) required autocomplete="off" class=(FIELD); }
                        }
                        details class="setting-help" { summary { (icon!("info-circle")) "More about this" } p { "Messages wait until then, and the chapters that came in the meantime arrive in one message. Times are the server's." } }
                    }
                    fieldset class="mt-6" {
                        legend class=(heading) { (icon!("lock")) "Private categories" }
                        div class="choices" { (choice("private_names", "", "Count only", !config.private_names)) (choice("private_names", "1", "Name the titles", config.private_names)) }
                        p class="mt-2 text-sm text-muted" { "Without names a message says \"1 new chapter in private categories\"." }
                    }
                (crate::pages::push::push_settings(push))
                h3 class="mt-8 font-semibold" { "Telegram" }
                @if let Some(why) = telegram.refused() {
                    p id="telegram-refused" role="alert" class="mt-3 rounded-md bg-surface p-3 text-sm text-highlight" {
                        "Telegram refused the last message for good: " (why) ". The bot may have been blocked, or its token replaced."
                    }
                }
                (telegram_setup(&state))
                @if has_telegram {
                    button type="button" id="test-message" class={ (BUTTON) " mt-4 border border-line" } { "Send a test message" }
                } @else {
                    p class="mt-4 text-sm text-muted" { "Set TELEGRAM_BOT_TOKEN and TELEGRAM_CHAT_ID on the server to get messages about new chapters." }
                }
            }
            p id="automation-state" role="status" class="mt-6 text-sm text-muted" {}
            (webhooks_settings(hooks, categories))
        }
    }
}

/// Connecting a bot, step by step; or what it is connected to. Not part of the automation form.
fn telegram_setup(state: &crate::telegram::State) -> Html {
    use crate::telegram::State as Bot;
    html! {
        div id="telegram-setup" class="mt-3 text-sm" data-telegram data-state=(match state { Bot::Server => "server", Bot::Connected { .. } => "connected", Bot::Connecting { problem: None, .. } => "waiting", Bot::Connecting { .. } => "problem", Bot::None => "none" }) {
            @match state {
                Bot::Server => { p class="text-muted" { "Set on the server with TELEGRAM_BOT_TOKEN and TELEGRAM_CHAT_ID, so it cannot be changed here." } }
                Bot::Connected { bot, chat, token_end } => {
                    div class="flex flex-wrap items-center gap-2" {
                        p id="telegram-connected" class="min-w-0 flex-1" {
                            "Connected: " b { "@" (bot) } " sends messages to " b { (chat) } ". " span class="text-muted" { "Token ending in …" (token_end) }
                        }
                        button type="button" class={ (BUTTON) " border border-line" } id="telegram-disconnect" { "Disconnect" }
                    }
                }
                _ => {
                    ol class="list-decimal space-y-3 pl-5" {
                        li {
                            "Make a bot: in Telegram, open "
                            a class="underline" href="https://t.me/BotFather" target="_blank" rel="noopener noreferrer" { "@BotFather" }
                            ", send " code { "/newbot" } ", and choose a name and a user name ending in bot. It answers with a token."
                        }
                        li {
                            "Paste the token here. It stays on the server, and only its last four characters are shown."
                            div class="mt-2 flex gap-2" {
                                input id="telegram-token" type="password" autocomplete="off" placeholder="123456:ABC-DEF…" aria-label="Bot token" class={ (FIELD) " min-w-0 flex-1" };
                                button type="button" class=(PRIMARY) id="telegram-check" { "Check" }
                            }
                        }
                        @if let Bot::Connecting { bot, link, code, problem } = state {
                            li {
                                @if !bot.is_empty() {
                                    "Open the bot and press Start: "
                                    a class={ (BUTTON) " border border-line" } id="telegram-open" href=(link) target="_blank" rel="noopener noreferrer" { (icon!("telegram")) "Open @" (bot) }
                                    p class="mt-1 text-muted" { "For a group, add the bot to it and send " code { (code) } " there. The code works once, for ten minutes." }
                                }
                                @match problem {
                                    None => { p id="telegram-waiting" class="mt-2 text-muted" role="status" { "Waiting for you to press Start…" } }
                                    Some(why) => {
                                        p id="telegram-problem" class="mt-2 text-highlight" role="alert" { (why) }
                                        div class="mt-2 flex gap-2" {
                                            input id="telegram-chat" autocomplete="off" placeholder="Chat ID, such as 123456789" aria-label="Chat ID" class={ (FIELD) " min-w-0 flex-1" };
                                            button type="button" class=(PRIMARY) id="telegram-chat-save" { "Connect" }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            p id="telegram-error" role="alert" hidden class="mt-2 text-highlight" {}
        }
    }
}

/// Webhooks: a list, and a form to add one. Outside the automation form, which saves on change.
fn webhooks_settings(hooks: &[crate::webhooks::Hook], categories: &[Category]) -> Html {
    use crate::webhooks::{Format, EVENTS};
    let label = |kind: &str| EVENTS.iter().find(|(k, _)| *k == kind).map_or(kind.to_string(), |(_, l)| l.to_string());
    let format = |f: Format| match f { Format::Json => "JSON", Format::Discord => "Discord", Format::Ntfy => "ntfy" };
    let own: Vec<&Category> = categories.iter().filter(|c| c.id != DEFAULT_CATEGORY).collect();
    html! {
        h2 class="mt-10 border-b border-line pb-2 font-bold" { "Webhooks" }
        p class="mt-3 text-sm text-muted" data-unit {
            "Mangarove calls these addresses when something happens: for Home Assistant, ntfy, Discord, n8n and others. "
            "Each call is signed with the webhook's secret; docs/automation.md in Mangarove's repository shows how to check it. Titles of private categories are only counted, as in messages."
        }
        ul id="webhooks" class="mt-3" {
            @for hook in hooks {
                li class="border-b border-line py-3" data-id=(hook.id) data-unit {
                    div class="flex flex-wrap items-center gap-2" {
                        p class="min-w-0 flex-1" {
                            span class="block truncate font-mono text-sm" { (hook.short_url()) }
                            span class="block text-xs text-muted" {
                                (format(hook.format)) ": " (hook.events.iter().map(|e| label(e)).collect::<Vec<_>>().join(", "))
                                @if !hook.categories.is_empty() {
                                    " · " (categories.iter().filter(|c| hook.categories.contains(&c.id)).map(|c| c.name.as_str()).collect::<Vec<_>>().join(", "))
                                }
                            }
                        }
                        button class=(BUTTON) data-webhook="test" { (icon!("send")) "Test" }
                        button class=(BUTTON) data-copy=(hook.secret) title="Copy the secret that signs its calls" { (icon!("key")) "Copy secret" }
                        button class=(BUTTON) data-webhook="remove" aria-label="Remove webhook" title="Remove" { (icon!("trash3")) }
                    }
                    @if hook.is_local() { p class="mt-1 text-xs text-muted" { "On this machine or your own network: check that this is the address you mean." } }
                    @if let Some(why) = &hook.off {
                        p class="mt-1 flex flex-wrap items-center gap-2 text-sm text-highlight" { (why) button class={ (BUTTON) " border border-line" } data-webhook="on" { (icon!("power")) "Switch on" } }
                    } @else if let Some(since) = hook.failing_since {
                        p class="mt-1 text-sm text-highlight" { "Failing since " (jiff::Timestamp::from_second(since).map(|t| t.strftime("%-d %b %H:%M UTC").to_string()).unwrap_or_default()) ". It is tried again a few times, and switched off after three days." }
                    }
                    p class="webhook-result mt-1 text-sm" role="status" hidden {}
                }
            }
        }
        @if hooks.len() < crate::webhooks::MOST_HOOKS {
            form id="new-webhook" class="mt-4 rounded-md bg-canvas p-3" data-unit {
                label class="grid gap-1 text-sm font-semibold" {
                    "Address"
                    input name="url" type="url" required placeholder="https://ntfy.sh/your-topic" autocomplete="off" class={ (FIELD) " w-full font-normal" };
                }
                label class="mt-3 grid gap-1 text-sm font-semibold" {
                    "Form"
                    select name="format" class={ (FIELD) " w-full font-normal" } autocomplete="off" {
                        option value="json" { "JSON (Home Assistant, n8n and others)" }
                        option value="discord" { "Discord" }
                        option value="ntfy" { "ntfy" }
                    }
                }
                fieldset class="mt-3" {
                    legend class="mb-1 text-sm font-semibold" { "When" }
                    @for (kind, text) in EVENTS {
                        label class="flex min-h-11 cursor-pointer items-center gap-3 text-sm" {
                            input type="checkbox" name="events" value=(kind) checked[kind == "new_chapters"] class="size-5 accent-brand" autocomplete="off"; (text)
                        }
                    }
                }
                @if !own.is_empty() {
                    fieldset class="mt-3" {
                        legend class="mb-1 text-sm font-semibold" { "Only titles in" }
                        div class="flex flex-wrap gap-x-5" {
                            @for category in &own {
                                label class="flex min-h-11 cursor-pointer items-center gap-3 text-sm" {
                                    input type="checkbox" name="categories" value=(category.id) class="size-5 accent-brand" autocomplete="off"; (category.name)
                                }
                            }
                        }
                        p class="text-xs text-muted" { "Tick none for the whole library." }
                    }
                }
                p id="new-webhook-error" role="alert" hidden class="mt-2 text-sm text-highlight" {}
                button class={ (PRIMARY) " mt-3" } { (icon!("plus-lg")) "Add webhook" }
            }
        }
    }
}

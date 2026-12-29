//! Work the server does by itself: its settings page.
use crate::app::*;
use crate::automation;
use crate::automation::{AHEAD_CHOICES, Config};
use crate::suwayomi::*;
use crate::ui::*;
use axum::{
    Json, Router,
    extract::State,
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Redirect, Response},
    routing::{get, post},
};
use maud::{Html, html};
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
    Token {
        token: String,
    },
    /// The chat typed in, for bots whose messages Mangarove cannot read.
    Chat {
        chat: String,
    },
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
    Add {
        url: String,
        format: crate::webhooks::Format,
        events: Vec<String>,
        #[serde(default)]
        categories: Vec<i64>,
    },
    Remove {
        id: String,
    },
    Test {
        id: String,
    },
    On {
        id: String,
    },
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
            let config = app.automation.config().await;
            let context = app.webhook_context(config.private_names).await;
            // Sent out, so in the language of messages.
            crate::i18n::within(&config.language, app.webhooks.test(&id, &context)).await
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

pub async fn configure_automation(State(app): Shared, headers: HeaderMap, Json(mut config): Json<automation::Config>) -> Response {
    if !is_own_request(&headers) || !config.is_valid() {
        return StatusCode::BAD_REQUEST.into_response();
    }
    let before = app.automation.config().await;
    // Only the setup walkthrough says it was gone through.
    config.setup = before.setup;
    let notes_change = config.notes != before.notes;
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
    let language = app.automation.config().await.language;
    outcome(crate::i18n::within(&language, async { app.automation.send(&tr!("message-telegram-test")).await }).await)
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
        s if s < 60 => tr!("automation-ago-now"),
        s if s < 3600 => tr!("automation-ago-minutes", count = s / 60),
        s if s < 86400 => tr!("automation-ago-hours", count = s / 3600),
        s => tr!("automation-ago-days", count = s / 86400),
    }
}

/// Komga and Kavita, set on the server: whether they are, and how the last scan went.
fn scanners_part(scanners: &crate::scanners::Scanners, config: &Config) -> Html {
    html! {
        h2 class="mt-10 border-b border-line pb-2 font-bold" { (tr!("automation-scanners")) }
        div class="mt-4" data-unit {
            h3 class="setting-legend" { (icon!("arrow-repeat")) (tr!("automation-scan-after")) }
            @if scanners.servers.is_empty() {
                p class="mt-1 text-sm text-muted" {
                    (tr_html!("automation-scan-help", link = html! {
                        a class="underline hover:text-fg" href={ (REPOSITORY) "/blob/main/docs/komga-kavita.md" } target="_blank" rel="noopener noreferrer" { (tr!("automation-scanners")) }
                    }))
                }
            } @else {
                ul id="scanners" class="mt-1 text-sm" {
                    @for server in &scanners.servers {
                        li class="py-1" {
                            span class="font-medium" { (server.kind.name()) }
                            @if !server.only.is_empty() { span class="text-muted" { ", " (server.only.join(", ")) } }
                            span class="text-muted" { ": " }
                            @match scanners.last(server) {
                                None => span class="text-muted" { (tr!("automation-scan-none")) },
                                Some((at, Ok(()))) => span class="text-muted" { (tr!("automation-scan-last", ago = ago(at))) },
                                Some((at, Err(cause))) => span class="text-highlight" role="alert" { (cause) " (" (ago(at)) ")." },
                            }
                        }
                    }
                }
                button type="button" class={ (BUTTON) " -ml-3" } id="scan-now" { (icon!("arrow-repeat")) (tr!("automation-scan-now")) }
            }
        }
        @if !scanners.servers.is_empty() {
            fieldset class="mt-6" {
                legend class="setting-legend" { (icon!("check2-all")) (tr!("automation-read-sync")) }
                div class="choices" {
                    label { input type="radio" name="read_sync" value="" autocomplete="off" checked[!config.read_sync]; span { (tr!("automation-off")) } }
                    label { input type="radio" name="read_sync" value="1" autocomplete="off" checked[config.read_sync]; span { (tr!("automation-on")) } }
                }
                @if config.read_sync {
                    ul id="read-sync" class="mt-2 text-sm" {
                        @for server in &scanners.servers {
                            @let waiting = scanners.waiting(server);
                            li class="py-1" {
                                span class="font-medium" { (server.kind.name()) }
                                span class="text-muted" { ": " }
                                @match scanners.marked(server) {
                                    None => span class="text-muted" { (tr!("automation-read-sync-none")) },
                                    Some((at, Ok(_))) => span class="text-muted" { (tr!("automation-read-sync-last", ago = ago(at))) },
                                    Some((at, Err(cause))) => span class="text-highlight" role="alert" { (cause) " (" (ago(at)) ")." },
                                }
                                @if waiting > 0 {
                                    span class="text-muted" { " " (tr!("automation-read-sync-waiting", count = waiting)) }
                                }
                            }
                        }
                    }
                }
                details class="setting-help" { summary { (icon!("info-circle")) (tr!("automation-more")) } p { (tr!("automation-read-sync-help")) } }
            }
        }
    }
}

pub fn automation_settings(
    config: &Config,
    categories: &[Category],
    telegram: &crate::telegram::Telegram,
    push: &crate::push::Push,
    hooks: &[crate::webhooks::Hook],
    privacy: &crate::privacy::Privacy,
    scanners: &crate::scanners::Scanners,
) -> Html {
    use crate::telegram::State as Bot;
    // Private categories stay out of sight here too; chosen ones are kept as they are.
    let shown: Vec<Category> = privacy.categories(categories.to_vec());
    let categories = shown.as_slice();
    let state = telegram.state();
    let has_telegram = matches!(state, Bot::Server | Bot::Connected { .. });
    let choice = |name: &str, value: &str, label: &str, is_on: bool| {
        html! { label { input type="radio" name=(name) value=(value) autocomplete="off" checked[is_on]; span { (label) } } }
    };
    // More than fit side by side on a phone.
    let menu = |name: &str, label: &str, options: Vec<(u32, String)>, chosen: u32| {
        html! { select name=(name) autocomplete="off" aria-label=(label) class={ (MENU) " w-full" } {
            @for (value, text) in options { option value=(value) selected[value == chosen] { (text) } }
        } }
    };
    let heading = "setting-legend";
    html! {
        details id="automation" class=(PART) {
            (section_head(icon!("lightning-charge"), &tr!("automation-title")))
            p class="text-sm text-muted" { (tr!("automation-intro")) }
            form id="automation-form" {
                h2 class="mt-8 border-b border-line pb-2 font-bold" { (tr!("automation-favourites-heading")) }
                fieldset class="mt-4" {
                    legend class=(heading) { (icon!("star")) (tr!("automation-favourites")) }
                    div class="choices" { (choice("favourites", "", &tr!("automation-off"), !config.favourites)) (choice("favourites", "1", &tr!("automation-on"), config.favourites)) }
                    p class="mt-2 text-sm text-muted" { (tr!("automation-favourites-help")) }
                    p class="mt-1 flex gap-2 text-sm text-highlight" { span class="mt-0.5 shrink-0" { (icon!("info-circle")) } span { (tr!("favourites-suwayomi-note")) } }
                }
                h2 class="mt-10 border-b border-line pb-2 font-bold" { (tr!("automation-downloads")) }
                fieldset class="mt-4" {
                    legend class=(heading) { (icon!("cloud-download")) (tr!("automation-ahead")) }
                    div class="choices" {
                        @for count in AHEAD_CHOICES {
                            (choice("ahead", &count.to_string(), &if count == 0 { tr!("automation-off") } else { count.to_string() }, config.ahead == count))
                        }
                    }
                    p class="mt-2 text-sm text-muted" { (tr!("automation-ahead-help")) }
                }
                // Only with favourites on; web/automation.js shows them as soon as they are.
                fieldset class="mt-6" data-favourites hidden[!config.favourites] {
                    legend class=(heading) { (icon!("star")) (tr!("automation-favourite-ahead")) }
                    div class="choices" {
                        @for count in AHEAD_CHOICES {
                            (choice("favourite_ahead", &count.to_string(), &if count == 0 { tr!("automation-favourite-ahead-same") } else { count.to_string() }, config.favourite_ahead == count))
                        }
                    }
                    p class="mt-2 text-sm text-muted" { (tr!("automation-favourite-ahead-help")) }
                }
                fieldset class="mt-6" {
                    legend class=(heading) { (icon!("trash3")) (tr!("automation-clean")) }
                    div class="choices" { (choice("clean", "", &tr!("automation-keep"), !config.clean)) (choice("clean", "1", &tr!("automation-delete"), config.clean)) }
                    p class="mt-2 text-sm text-muted" { (tr!("automation-clean-help")) }
                }
                fieldset class="mt-6" {
                    legend class=(heading) { (icon!("download")) (tr!("automation-download-new")) }
                    div class="choices" { (choice("download_new", "", &tr!("automation-off"), !config.download_new)) (choice("download_new", "1", &tr!("automation-on"), config.download_new)) }
                    details class="setting-help" { summary { (icon!("info-circle")) (tr!("automation-more")) } p { (tr!("automation-download-new-help")) } }
                }
                fieldset class="mt-6" {
                    legend class=(heading) { (icon!("stack")) (tr!("automation-new-most")) }
                    div class="choices" {
                        @for most in crate::automation::NEW_MOST_CHOICES {
                            (choice("download_new_most", &most.to_string(), &most.to_string(), config.download_new_most == most))
                        }
                    }
                    p class="mt-2 text-sm text-muted" { (tr!("automation-new-most-help")) }
                }
                fieldset class="mt-6" {
                    legend class=(heading) { (icon!("hdd")) (tr!("automation-limit")) }
                    (menu("limit", &tr!("automation-limit"), crate::space::LIMIT_CHOICES.iter().map(|&limit| (limit as u32, if limit == 0 { tr!("automation-no-limit") } else { limit.to_string() })).collect(), config.limit as u32))
                }
                fieldset class="mt-6" {
                    legend class=(heading) { (icon!("exclamation-octagon")) (tr!("automation-at-limit")) }
                    div class="choices" {
                        (choice("at_limit", "stop", &tr!("automation-at-limit-stop"), config.at_limit == crate::space::AtLimit::Stop))
                        (choice("at_limit", "oldest", &tr!("automation-at-limit-oldest"), config.at_limit == crate::space::AtLimit::Oldest))
                    }
                    details class="setting-help" { summary { (icon!("info-circle")) (tr!("automation-more")) } p { (tr!("automation-at-limit-help")) } }
                }
                h2 class="mt-10 border-b border-line pb-2 font-bold" { (tr!("automation-chapters")) }
                fieldset class="mt-4" {
                    legend class=(heading) { (icon!("file-earmark-minus")) (tr!("automation-notes")) }
                    div class="choices" {
                        (choice("notes", "off", &tr!("automation-off"), config.notes == crate::notes::Rule::Off))
                        (choice("notes", "notes", &tr!("automation-notes-only"), config.notes == crate::notes::Rule::Notes))
                        (choice("notes", "all", &tr!("automation-notes-all"), config.notes == crate::notes::Rule::All))
                    }
                    details class="setting-help" { summary { (icon!("info-circle")) (tr!("automation-more")) } p { (tr!("automation-notes-help")) } }
                }
                h2 class="mt-10 border-b border-line pb-2 font-bold" { (tr!("automation-sources")) }
                fieldset class="mt-4" {
                    legend class=(heading) { (icon!("broadcast")) (tr!("automation-source-checks")) }
                    (menu("source_checks", &tr!("automation-source-checks"), crate::status::EVERY_CHOICES.iter().map(|&hours| (hours, match hours { 0 => tr!("automation-off"), 24 => tr!("automation-daily"), h => tr!("automation-every-hours", count = h) })).collect(), config.source_checks))
                    p class="mt-2 text-sm text-muted" { (tr!("automation-source-checks-help")) }
                }
                h2 class="mt-10 border-b border-line pb-2 font-bold" { (tr!("automation-other-sites")) }
                fieldset class="mt-4" {
                    legend class=(heading) { (icon!("globe")) (tr!("automation-anilist")) }
                    div class="choices" { (choice("anilist", "", &tr!("automation-off"), !config.anilist)) (choice("anilist", "1", &tr!("automation-on"), config.anilist)) }
                    details class="setting-help" { summary { (icon!("info-circle")) (tr!("automation-more")) } p { (tr!("automation-anilist-help")) } }
                }
                fieldset class="mt-4" {
                    legend class=(heading) { (icon!("broadcast")) (tr!("automation-mangaupdates")) }
                    div class="choices" { (choice("mangaupdates", "", &tr!("automation-off"), !config.mangaupdates)) (choice("mangaupdates", "1", &tr!("automation-on"), config.mangaupdates)) }
                    details class="setting-help" { summary { (icon!("info-circle")) (tr!("automation-more")) } p { (tr!("automation-mangaupdates-help")) } }
                }
                (scanners_part(scanners, config))
                h2 class="mt-10 border-b border-line pb-2 font-bold" { (tr!("automation-new-chapters")) }
                    fieldset class="mt-4" {
                        legend class=(heading) { (icon!("bell")) (tr!("automation-notify")) }
                        div class="choices" { (choice("notify", "", &tr!("automation-off"), !config.notify)) (choice("notify", "1", &tr!("automation-on"), config.notify)) }
                        details class="setting-help" { summary { (icon!("info-circle")) (tr!("automation-more")) } p { (tr!("automation-notify-help")) } }
                    }
                    fieldset class="mt-6" {
                        legend class=(heading) { (icon!("collection")) (tr!("automation-categories")) }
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
                        p class="text-sm text-muted" { (tr!("automation-categories-help")) }
                    }
                    fieldset class="mt-6" data-favourites hidden[!config.favourites] {
                        legend class=(heading) { (icon!("star")) (tr!("automation-favourites-only")) }
                        div class="choices" { (choice("favourites_only", "", &tr!("automation-off"), !config.favourites_only)) (choice("favourites_only", "1", &tr!("automation-on"), config.favourites_only)) }
                        p class="mt-2 text-sm text-muted" { (tr!("automation-favourites-only-help")) }
                    }
                    fieldset class="mt-6" {
                        legend class=(heading) { (icon!("moon")) (tr!("automation-quiet")) }
                        div class="choices" { (choice("quiet", "", &tr!("automation-off"), !config.quiet)) (choice("quiet", "1", &tr!("automation-on"), config.quiet)) }
                        @let (from, to) = config.quiet_hours();
                        div class="mt-3 flex flex-wrap items-center gap-3 text-sm" {
                            label class="flex items-center gap-2" { (tr!("automation-quiet-from")) input type="time" name="quiet_from" value=(from) required autocomplete="off" class=(FIELD); }
                            label class="flex items-center gap-2" { (tr!("automation-quiet-to")) input type="time" name="quiet_to" value=(to) required autocomplete="off" class=(FIELD); }
                        }
                        details class="setting-help" { summary { (icon!("info-circle")) (tr!("automation-more")) } p { (tr!("automation-quiet-help")) } }
                    }
                    fieldset class="mt-6" {
                        legend class=(heading) { (icon!("lock")) (tr!("automation-private")) }
                        div class="choices" { (choice("private_names", "", &tr!("automation-private-count"), !config.private_names)) (choice("private_names", "1", &tr!("automation-private-names"), config.private_names)) }
                        p class="mt-2 text-sm text-muted" { (tr!("automation-private-help")) }
                    }
                    fieldset class="mt-6" {
                        legend class=(heading) { (icon!("chat-left-text")) (tr!("automation-language")) }
                        select name="language" autocomplete="off" aria-label=(tr!("automation-language")) class=(MENU) {
                            option value="" selected[config.language.is_empty()] { (tr!("automation-language-default")) }
                            @for language in crate::i18n::LANGUAGES {
                                option value=(language.code) selected[config.language == language.code] {
                                    @if language.finished { (language.name) } @else { (tr!("automation-language-unfinished", name = language.name)) }
                                }
                            }
                        }
                        p class="mt-2 text-sm text-muted" { (tr!("automation-language-help")) }
                    }
                (crate::pages::push::push_settings(push))
                h3 class="mt-8 font-semibold" { "Telegram" }
                @if let Some(why) = telegram.refused() {
                    p id="telegram-refused" role="alert" class="mt-3 rounded-md bg-surface p-3 text-sm text-highlight" {
                        (tr!("automation-telegram-refused", why = why))
                    }
                }
                (telegram_setup(&state))
                @if has_telegram {
                    button type="button" id="test-message" class={ (BUTTON) " mt-4 border border-line" } { (tr!("automation-telegram-test")) }
                } @else {
                    p class="mt-4 text-sm text-muted" { (tr!("automation-telegram-unset")) }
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
                Bot::Server => { p class="text-muted" { (tr!("automation-telegram-server")) } }
                Bot::Connected { bot, chat, token_end } => {
                    div class="flex flex-wrap items-center gap-2" {
                        p id="telegram-connected" class="min-w-0 flex-1" {
                            (tr_html!("automation-telegram-connected", bot = html! { b { "@" (bot) } }, chat = html! { b { (chat) } })) " " span class="text-muted" { (tr!("automation-telegram-token-end", end = token_end)) }
                        }
                        button type="button" class={ (BUTTON) " border border-line" } id="telegram-disconnect" { (tr!("automation-telegram-disconnect")) }
                    }
                }
                _ => {
                    ol class="list-decimal space-y-3 pl-5" {
                        li {
                            (tr_html!("automation-telegram-step-bot",
                                botfather = html! { a class="underline" href="https://t.me/BotFather" target="_blank" rel="noopener noreferrer" { "@BotFather" } },
                                command = html! { code { "/newbot" } }))
                        }
                        li {
                            (tr!("automation-telegram-step-token"))
                            div class="mt-2 flex gap-2" {
                                input id="telegram-token" type="password" autocomplete="off" placeholder="123456:ABC-DEF…" aria-label=(tr!("automation-telegram-token-label")) class={ (FIELD) " min-w-0 flex-1" };
                                button type="button" class=(PRIMARY) id="telegram-check" { (tr!("automation-telegram-check")) }
                            }
                        }
                        @if let Bot::Connecting { bot, link, code, problem } = state {
                            li {
                                @if !bot.is_empty() {
                                    (tr_html!("automation-telegram-step-start", open = html! {
                                        a class={ (BUTTON) " border border-line" } id="telegram-open" href=(link) target="_blank" rel="noopener noreferrer" { (icon!("telegram")) (tr!("automation-telegram-open", bot = bot)) }
                                    }))
                                    p class="mt-1 text-muted" { (tr_html!("automation-telegram-group", code = html! { code { (code) } })) }
                                }
                                @match problem {
                                    None => { p id="telegram-waiting" class="mt-2 text-muted" role="status" { (tr!("automation-telegram-waiting")) } }
                                    Some(why) => {
                                        p id="telegram-problem" class="mt-2 text-highlight" role="alert" { (why) }
                                        div class="mt-2 flex gap-2" {
                                            input id="telegram-chat" autocomplete="off" placeholder=(tr!("automation-telegram-chat-example")) aria-label=(tr!("automation-telegram-chat-label")) class={ (FIELD) " min-w-0 flex-1" };
                                            button type="button" class=(PRIMARY) id="telegram-chat-save" { (tr!("automation-telegram-connect")) }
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
    use crate::webhooks::{EVENTS, Format};
    let label = crate::webhooks::event_label;
    let format = |f: Format| match f {
        Format::Json => "JSON",
        Format::Discord => "Discord",
        Format::Ntfy => "ntfy",
    };
    let own: Vec<&Category> = categories.iter().filter(|c| c.id != DEFAULT_CATEGORY).collect();
    html! {
        h2 class="mt-10 border-b border-line pb-2 font-bold" { (tr!("automation-webhooks")) }
        p class="mt-3 text-sm text-muted" data-unit {
            (tr!("automation-webhooks-intro"))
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
                        button class=(BUTTON) data-webhook="test" { (icon!("send")) (tr!("automation-webhook-test")) }
                        button class=(BUTTON) data-copy=(hook.secret) title=(tr!("automation-webhook-copy-title")) { (icon!("key")) (tr!("automation-webhook-copy")) }
                        button class=(BUTTON) data-webhook="remove" aria-label=(tr!("automation-webhook-remove-label")) title=(tr!("automation-webhook-remove")) { (icon!("trash3")) }
                    }
                    @if hook.is_local() { p class="mt-1 text-xs text-muted" { (tr!("automation-webhook-local")) } }
                    @if let Some(why) = &hook.off {
                        p class="mt-1 flex flex-wrap items-center gap-2 text-sm text-highlight" { (why) button class={ (BUTTON) " border border-line" } data-webhook="on" { (icon!("power")) (tr!("automation-webhook-switch-on")) } }
                    } @else if let Some(since) = hook.failing_since {
                        p class="mt-1 text-sm text-highlight" { (tr!("automation-webhook-failing", since = jiff::Timestamp::from_second(since).map(|t| crate::i18n::date("day-mon-time-utc", &t.to_zoned_datetime(jiff::tz::TimeZone::UTC))).unwrap_or_default())) }
                    }
                    p class="webhook-result mt-1 text-sm" role="status" hidden {}
                }
            }
        }
        @if hooks.len() < crate::webhooks::MOST_HOOKS {
            form id="new-webhook" class="mt-4 rounded-md bg-canvas p-3" data-unit {
                label class="grid gap-1 text-sm font-semibold" {
                    (tr!("automation-webhook-address"))
                    input name="url" type="url" required placeholder="https://ntfy.sh/your-topic" autocomplete="off" class={ (FIELD) " w-full font-normal" };
                }
                label class="mt-3 grid gap-1 text-sm font-semibold" {
                    (tr!("automation-webhook-form"))
                    select name="format" class={ (MENU) " w-full font-normal" } autocomplete="off" {
                        option value="json" { (tr!("automation-webhook-json")) }
                        option value="discord" { "Discord" }
                        option value="ntfy" { "ntfy" }
                    }
                }
                fieldset class="mt-3" {
                    legend class="mb-1 text-sm font-semibold" { (tr!("automation-webhook-when")) }
                    @for kind in EVENTS {
                        label class="flex min-h-11 cursor-pointer items-center gap-3 text-sm" {
                            input type="checkbox" name="events" value=(kind) checked[kind == "new_chapters"] class="size-5 accent-brand" autocomplete="off"; (label(kind))
                        }
                    }
                }
                @if !own.is_empty() {
                    fieldset class="mt-3" {
                        legend class="mb-1 text-sm font-semibold" { (tr!("automation-webhook-categories")) }
                        div class="flex flex-wrap gap-x-5" {
                            @for category in &own {
                                label class="flex min-h-11 cursor-pointer items-center gap-3 text-sm" {
                                    input type="checkbox" name="categories" value=(category.id) class="size-5 accent-brand" autocomplete="off"; (category.name)
                                }
                            }
                        }
                        p class="text-xs text-muted" { (tr!("automation-webhook-categories-help")) }
                    }
                }
                p id="new-webhook-error" role="alert" hidden class="mt-2 text-sm text-highlight" {}
                button class={ (PRIMARY) " mt-3" } { (icon!("plus-lg")) (tr!("automation-webhook-add")) }
            }
        }
    }
}

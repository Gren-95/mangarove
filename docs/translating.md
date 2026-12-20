# Translating

Every text Mangarove shows lives in `locales/<language>/`, one file per area of the app, written in
[Fluent](https://projectfluent.org). English (`locales/en/`) is the source: a text is written
there first, and other languages translate it.

## Languages

| Language | Code | State |
|---|---|---|
| English | `en` | Finished |
| Deutsch (German) | `de` | Machine translated, waiting for a fluent speaker to read it |
| 日本語 (Japanese) | `ja` | Machine translated, waiting for a fluent speaker to read it |
| Eesti (Estonian) | `et` | Machine translated, waiting for a fluent speaker to read it |
| Español (Spanish) | `es` | Machine translated, waiting for a fluent speaker to read it |
| Português, Brasil (Brazilian Portuguese) | `pt-BR` | Machine translated, waiting for a fluent speaker to read it |
| Français (French) | `fr` | Machine translated, waiting for a fluent speaker to read it |
| Русский (Russian) | `ru` | Machine translated, waiting for a fluent speaker to read it |
| 简体中文 (Simplified Chinese) | `zh-Hans` | Machine translated, waiting for a fluent speaker to read it |
| 한국어 (Korean) | `ko` | Machine translated, waiting for a fluent speaker to read it |
| Bahasa Indonesia (Indonesian) | `id` | Machine translated, waiting for a fluent speaker to read it |

Reading one of these is the most useful help: open the files in `locales/<code>/`, or choose the
language under Settings, This device, and use Mangarove for a while. Fix what reads wrong, or open
an issue that quotes it. Once a fluent speaker has read all of it, the language is marked finished.

`cargo test missing -- --nocapture` lists what each language still misses.

A language is offered once all of its text is translated and a fluent speaker has read it. Until
then it can be chosen in Settings, marked as unfinished, but it is never picked from the browser's
languages.

## How Mangarove picks a language

The language set under Settings, This device, or else the first language of the browser that is
finished, or else English. Messages to Telegram and notifications use the language set under
Automation, because they are not tied to a device.

Titles, chapter names and tags come from the sources and stay as they are.

## Adding a language

1. Copy `locales/en/` to `locales/<code>/`, with the code as in `lang`: `de`, `pt-BR`, `zh-Hans`.
2. Translate the text after each `=`. Keep the key before it, and keep `{ $name }` variables as they
   are: they are filled in, for example with a number or a title.
3. Add the language to `LANGUAGES` in `src/i18n.rs`, with `finished: false`.
4. Add its code to the `lang` setting in `src/settings.rs`, and its name to `setting-lang-<code>` in
   `locales/en/settings.ftl` (the name in the language itself).
5. Run the tests: they fail when a language has a key English no longer has, or when a text does
   not keep the variables of its English text.

### Plurals

Fluent chooses the words for a number:

```
chapters-read = { $count ->
    [one] { $count } chapter read
   *[other] { $count } chapters read
}
```

Each language has its own kinds of number (Russian has `one`, `few`, `many` and `other`, Japanese
only `other`). Use the ones your language needs: see the
[plural rules](https://www.unicode.org/cldr/charts/latest/supplemental/language_plural_rules.html).

### Dates

Month and weekday names are in `common.ftl`, with the order of day, month and year in the `date-`
texts. Change the order there for your language, not in the code.

### Things to check

- Words can be much longer than in English. Look at buttons, the bottom bar and the filters on a
  small phone.
- The included font only has Latin letters; other scripts use the device's fonts.
- A comment (`#`) before a text says where it shows when that is not clear by itself.

## For developers

- **In Rust:** `tr!("key")`, or `tr!("key", count = n, title = name)` with variables. Numbers choose
  plurals. For a text with a link or other markup in it, `tr_html!("key", link = html! { a href="/x" { (tr!("link-text")) } })`.
  Markup goes first; plain variables after a `;`.
- **In scripts:** `tx("js-key")` or `tx("js-key", { n: 3 })`. Keys for scripts start with `js-`; the
  page carries them (see `texts_json` in `src/i18n.rs`).
- **Keys** are lowercase words with dashes, starting with the area: `library-empty`,
  `title-continue`. Whole sentences, never pieces glued together, because word order differs
  between languages: put the variable inside the sentence.
- **Keys made at run time**, such as `setting-theme` for the settings table, use one of the
  prefixes in `MADE_AT_RUN_TIME` in `src/i18n/tests.rs`.
- **Dates:** `i18n::date("day-month", &when)`, never `strftime` with month or weekday names.
- **The tests** fail when a key is used but missing, when a key is no longer used, and when text is
  written into the code directly. A string that only looks like words, such as a value compared
  in code, gets `// not text` at the end of its line.
- Error details from Suwayomi and from sources stay as they come, in English.

//! Filtering, the same on every page: a bar with one button for the filters and one for the order,
//! what is on as chips under it, and the panel each button opens, with a row for every filter.
use crate::ui::{BUTTON, MENU, TOGGLE};
use maud::{Html, html};

/// One of the choices in a row, and the address that makes it.
pub struct Choice {
    pub label: String,
    pub address: String,
    pub is_on: bool,
    pub count: Option<usize>,
}

impl Choice {
    pub fn new(label: String, is_on: bool, address: String) -> Self {
        Self { label, address, is_on, count: None }
    }
}

/// A filter that is on, and the address without it.
pub struct Chip {
    pub label: String,
    pub address: String,
}

impl Chip {
    /// For a filter that keeps or leaves out what it names.
    pub fn of(name: &str, keep: bool, address: String) -> Self {
        Self { label: if keep { name.to_string() } else { tr!("common-filter-hidden", name = name) }, address }
    }
}

const CHIP: &str = "inline-flex min-h-9 items-center gap-2 rounded-full border border-brand bg-brand/15 px-3 text-sm font-medium text-fg hover:bg-brand/30";

/// The button that opens the filters. `count`: how many are on.
pub fn filter_button(count: usize) -> Html {
    html! {
        button type="button" class=(TOGGLE) data-open="filters" aria-haspopup="dialog" {
            (icon!("sliders")) span class="name" { (tr!("common-filters")) }
            span data-filter-count=(count) class="min-w-5 rounded-full bg-brand px-1.5 text-center text-xs font-bold leading-5 tabular-nums text-on-brand" hidden[count == 0] { (count) }
        }
    }
}

/// The button that opens the order, named by the one chosen.
pub fn order_button(chosen: &str) -> Html {
    html! {
        button type="button" class=(TOGGLE) data-open="order" aria-haspopup="dialog" title=(tr!("library-sort-by")) {
            (icon!("sort-down")) span class="name" { (chosen) }
        }
    }
}

/// What is on, each taken off by a tap.
pub fn chips(chips: &[Chip]) -> Html {
    html! {
        @if !chips.is_empty() {
            div class="filter-chips flex basis-full flex-wrap gap-2" {
                @for chip in chips {
                    a class=(CHIP) href=(chip.address) data-replace title=(tr!("common-filter-remove", name = &chip.label)) { (chip.label) (icon!("x-lg")) }
                }
            }
        }
    }
}

/// The panel a button opens: from the bottom on phones, under the button elsewhere. It stays open
/// while choosing (web/app.js). `clear`: the address without any filter, when some are on.
pub fn panel(id: &str, title: &str, clear: Option<String>, body: Html) -> Html {
    html! {
        dialog id=(id) class="sheet" data-under aria-labelledby={ (id) "-title" } {
            div class="sheet-head" {
                // Takes the focus when the panel opens, so no button looks chosen.
                h2 id={ (id) "-title" } tabindex="-1" autofocus class="min-w-0 flex-1 truncate font-bold outline-none" { (title) }
                @if let Some(address) = clear { a class={ (BUTTON) " text-highlight" } href=(address) data-replace { (tr!("common-filters-clear")) } }
                button class=(BUTTON) data-close aria-label=(tr!("common-close")) { (icon!("x-lg")) }
            }
            div class="sheet-body" { (body) }
        }
    }
}

/// One filter: its name, and every choice in sight.
pub fn row(name: &str, choices: &[Choice]) -> Html {
    around(
        "group",
        name,
        html! {
            @for choice in choices {
                a class={ (CHOICE) " aria-[current]:bg-fg aria-[current]:font-semibold aria-[current]:text-surface" } href=(choice.address) data-replace aria-current=[choice.is_on.then_some("true")] {
                    (choice.label)
                }
            }
        },
    )
}

const CHOICE: &str = "inline-flex min-h-11 min-w-0 flex-auto cursor-pointer items-center justify-center gap-1.5 rounded-md px-2.5 text-center text-sm leading-tight text-muted hover:text-fg";

/// The name and its choices: on one line where they fit. The choices never take a second one: their
/// words break instead, and what needs more room is a drop-down (`one_of`).
fn around(role: &str, name: &str, choices: Html) -> Html {
    html! {
        div role=(role) aria-label=(name) class="mt-3 flex flex-wrap items-center gap-x-4 gap-y-1.5" {
            span class="flex-[999_1_auto] text-sm font-medium" { (name) }
            div class="flex max-w-full flex-auto gap-1 rounded-lg bg-canvas p-0.75" { (choices) }
        }
    }
}

/// Any, only these, or without them. `address` makes the address for each.
pub fn any_only_hide(name: &str, state: Option<bool>, address: impl Fn(Option<bool>) -> String) -> Html {
    row(
        name,
        &[
            Choice::new(tr!("common-filter-any"), state.is_none(), address(None)),
            Choice::new(tr!("common-filter-only"), state == Some(true), address(Some(true))),
            Choice::new(tr!("common-filter-hide"), state == Some(false), address(Some(false))),
        ],
    )
}

/// Any, or only these.
pub fn any_only(name: &str, is_on: bool, address: impl Fn(bool) -> String) -> Html {
    row(
        name,
        &[Choice::new(tr!("common-filter-any"), !is_on, address(false)), Choice::new(tr!("common-filter-only"), is_on, address(true))],
    )
}

/// One value out of those there are, with how many titles have each: a drop-down, as they can be
/// many and long.
pub fn one_of(name: &str, chosen: &str, values: &[(&str, usize)], address: impl Fn(&str) -> String) -> Html {
    html! {
        label class="mt-3 flex items-center gap-x-4" {
            span class="text-sm font-medium" { (name) }
            select data-go autocomplete="off" class={ (MENU) " ml-auto w-60 min-w-0 shrink" } {
                @for choice in values_of(chosen, values, address) {
                    option value=(choice.address) selected[choice.is_on] { (choice.label) @if let Some(count) = choice.count { " (" (count) ")" } }
                }
            }
        }
    }
}

fn values_of(chosen: &str, values: &[(&str, usize)], address: impl Fn(&str) -> String) -> Vec<Choice> {
    let mut choices = vec![Choice::new(tr!("common-filter-any"), chosen.is_empty(), address(""))];
    // Another filter can rule the chosen value out; still show what is chosen.
    if !chosen.is_empty() && !values.iter().any(|(value, _)| *value == chosen) {
        choices.push(Choice::new(chosen.to_string(), true, address(chosen)));
    }
    choices.extend(
        values
            .iter()
            .map(|(value, count)| Choice { count: Some(*count), ..Choice::new(value.to_string(), *value == chosen, address(value)) }),
    );
    choices
}

/// A filter kept on the device (web/browse.js). The first option is the usual one.
pub struct Switch {
    pub key: &'static str,
    pub name: String,
    pub hint: String,
    /// The value, its name, and the chip shown while it is chosen.
    pub options: Vec<(&'static str, String, String)>,
}

pub fn switch_row(switch: &Switch) -> Html {
    html! {
        div data-switch=(switch.key) title=(switch.hint) {
            (around("radiogroup", &switch.name, html! {
                @for (i, (value, label, _)) in switch.options.iter().enumerate() {
                    label class={ (CHOICE) " relative has-checked:bg-fg has-checked:font-semibold has-checked:text-surface" } {
                        input type="radio" class="sr-only" name=(switch.key) value=(value) autocomplete="off" checked[i == 0]; (label)
                    }
                }
            }))
        }
    }
}

/// The chips of those filters: web/browse.js shows the ones that are on.
pub fn switch_chips(switches: &[Switch]) -> Html {
    html! {
        div id="switch-chips" class="filter-chips flex basis-full flex-wrap gap-2" hidden {
            @for switch in switches {
                @for (value, _, chip) in switch.options.iter().skip(1) {
                    button type="button" class=(CHIP) data-chip=(switch.key) value=(value) title=(tr!("common-filter-remove", name = chip)) hidden { (chip) (icon!("x-lg")) }
                }
            }
        }
    }
}

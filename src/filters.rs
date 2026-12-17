//! The filters of a source. Each one travels in the address as `<kind><position>[.<position in group>]`,
//! for example `t4.2=1`, so a filtered list can be reloaded, shared and gone back to.
use crate::suwayomi::{Filter, FilterKind};
use maud::{html, Markup, PreEscaped};
use serde_json::{json, Value};
use std::collections::BTreeMap;

pub type Chosen = BTreeMap<String, String>;

/// Keeps the filter parameters of an address and drops everything else.
pub fn from_query(query: &std::collections::HashMap<String, String>) -> Chosen {
    query.iter().filter(|(name, value)| change(name, value).is_some()).map(|(n, v)| (n.clone(), v.clone())).collect()
}

/// The chosen filters in the form Suwayomi expects.
pub fn changes(chosen: &Chosen) -> Vec<Value> {
    chosen.iter().filter_map(|(name, value)| change(name, value)).collect()
}

fn change(name: &str, value: &str) -> Option<Value> {
    let kind = name.chars().next()?;
    let mut places = name[kind.len_utf8()..].split('.').map(str::parse::<u32>);
    let outer = places.next()?.ok()?;
    let inner = places.next().transpose().ok()?;
    if places.next().is_some() {
        return None;
    }
    let mut state = match kind {
        'c' => json!({ "checkBoxState": value == "1" }),
        't' => json!({ "triState": match value { "1" => "INCLUDE", "2" => "EXCLUDE", _ => "IGNORE" } }),
        's' => json!({ "selectState": value.parse::<u32>().ok()? }),
        'x' => json!({ "textState": value }),
        'o' => {
            let (index, direction) = value.split_once('-')?;
            json!({ "sortState": { "index": index.parse::<u32>().ok()?, "ascending": direction == "up" } })
        }
        _ => return None,
    };
    state["position"] = json!(inner.unwrap_or(outer));
    Some(if inner.is_some() { json!({ "position": outer, "groupChange": state }) } else { state })
}

macro_rules! icon {
    ($name:literal) => {
        PreEscaped(include_str!(concat!("../assets/icons/", $name, ".svg")))
    };
}

/// The form inside the filter dialog.
pub fn form(filters: &[Filter], chosen: &Chosen) -> Markup {
    html! {
        @for (i, filter) in filters.iter().enumerate() {
            @match &filter.kind {
                FilterKind::Group { filters } => {
                    details class="border-b border-line" open[filters.iter().enumerate().any(|(j, f)| chosen.contains_key(&name(f, i, Some(j))))] {
                        summary class="cursor-pointer py-3 text-sm font-semibold" { (filter.name) }
                        div class="flex flex-wrap gap-2 pb-4" {
                            @for (j, inner) in filters.iter().enumerate() { (control(inner, &name(inner, i, Some(j)), chosen)) }
                        }
                    }
                }
                _ => div class="flex flex-wrap border-b border-line py-3" { (control(filter, &name(filter, i, None), chosen)) }
            }
        }
    }
}

fn name(filter: &Filter, outer: usize, inner: Option<usize>) -> String {
    let kind = match filter.kind {
        FilterKind::CheckBox { .. } => "c",
        FilterKind::TriState { .. } => "t",
        FilterKind::Select { .. } => "s",
        FilterKind::Text { .. } => "x",
        FilterKind::Sort { .. } => "o",
        FilterKind::Group { .. } | FilterKind::Other => "-",
    };
    inner.map_or_else(|| format!("{kind}{outer}"), |inner| format!("{kind}{outer}.{inner}"))
}

/// `data-default` lets the browser leave unchanged filters out of the address.
fn control(filter: &Filter, name: &str, chosen: &Chosen) -> Markup {
    let value = |default: String| (chosen.get(name).cloned().unwrap_or_else(|| default.clone()), default);
    let pick = |options: Vec<(String, String)>, (value, default): (String, String)| {
        html! {
            label class="flex w-full items-center justify-between gap-4 text-sm" {
                span { (filter.name) }
                select name=(name) data-default=(default) class="min-h-11 max-w-3/5 rounded-md border border-line bg-canvas px-2" {
                    @for (key, label) in &options { option value=(key) selected[*key == value] { (label) } }
                }
            }
        }
    };
    let cycle = |states: u8, (value, default): (String, String)| {
        html! {
            button type="button" class="cycle" data-states=(states) data-state=(value) {
                input type="hidden" name=(name) value=(value) data-default=(default);
                span class="on" { (icon!("check2")) } span class="off" { (icon!("x-lg")) } (filter.name)
            }
        }
    };
    match &filter.kind {
        FilterKind::CheckBox { default } => cycle(2, value(u8::from(*default).to_string())),
        FilterKind::TriState { default } => {
            let state = match default.as_str() { "INCLUDE" => "1", "EXCLUDE" => "2", _ => "0" };
            cycle(3, value(state.into()))
        }
        FilterKind::Select { values, default } => {
            pick(values.iter().enumerate().map(|(i, v)| (i.to_string(), v.clone())).collect(), value(default.to_string()))
        }
        FilterKind::Sort { values, default } => {
            let key = |index: usize, up: bool| format!("{index}-{}", if up { "up" } else { "down" });
            let options = values.iter().enumerate().flat_map(|(i, v)| [(key(i, false), format!("{v}, descending")), (key(i, true), format!("{v}, ascending"))]);
            let start = default.as_ref().map(|d| key(d.index, d.ascending));
            let none = start.is_none().then(|| (String::new(), "Default".to_string()));
            pick(none.into_iter().chain(options).collect(), value(start.unwrap_or_default()))
        }
        FilterKind::Text { default } => {
            let (value, default) = value(default.clone());
            html! {
                label class="w-full text-sm" { span class="mb-2 block" { (filter.name) }
                    input name=(name) value=(value) data-default=(default) autocomplete="off" class="min-h-11 w-full rounded-md border border-line bg-canvas px-3 text-base";
                }
            }
        }
        FilterKind::Group { .. } => html! {},
        FilterKind::Other => html! { p class="text-sm text-muted" { (filter.name) } },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn turns_parameters_into_changes() {
        assert_eq!(change("t4.2", "2"), Some(json!({ "position": 4, "groupChange": { "position": 2, "triState": "EXCLUDE" } })));
        assert_eq!(change("c1", "1"), Some(json!({ "position": 1, "checkBoxState": true })));
        assert_eq!(change("o7", "3-up"), Some(json!({ "position": 7, "sortState": { "index": 3, "ascending": true } })));
    }

    #[test]
    fn ignores_parameters_that_are_not_filters() {
        for (name, value) in [("q", "text"), ("page", "2"), ("t1.2.3", "1"), ("s1", "x"), ("o1", "3"), ("", ""), ("é1", "1"), ("t", "1")] {
            assert_eq!(change(name, value), None, "{name}");
        }
    }
}

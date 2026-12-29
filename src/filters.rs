//! The filters of a source. Each one travels in the address as `<kind><position>[.<position in group>]`,
//! for example `t4.2=1`, so a filtered list can be reloaded, shared and gone back to.
use crate::suwayomi::{Filter, FilterKind};
use maud::{Html, html};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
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

/// A chosen filter by the names leading to it, as saved searches keep it: a source update that
/// moves its filters around changes their positions, not their names.
#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub struct Named {
    /// The filter's name, after the name of its group if it is in one.
    pub path: Vec<String>,
    /// The kind, as in the address: c, t, s, x or o.
    pub kind: String,
    pub value: String,
}

impl Named {
    pub fn label(&self) -> String {
        self.path.join(": ")
    }
}

/// The chosen filters by name. Ones the list does not have are left out.
pub fn named(filters: &[Filter], chosen: &Chosen) -> Vec<Named> {
    chosen
        .iter()
        .filter_map(|(param, value)| {
            let kind = param.chars().next()?;
            let mut places = param[1..].split('.').map(|p| p.parse::<usize>().ok());
            let outer = filters.get(places.next()??)?;
            let path = match places.next() {
                Some(inner) => match &outer.kind {
                    FilterKind::Group { filters } => vec![outer.name.clone(), filters.get(inner?)?.name.clone()],
                    _ => return None,
                },
                None => vec![outer.name.clone()],
            };
            Some(Named { path, kind: kind.to_string(), value: value.clone() })
        })
        .collect()
}

/// Finds saved filters in the source's list as it is now. Returns the address parameters, and the
/// names of filters that are gone, have another kind now, or no longer have the chosen value.
pub fn find_again(filters: &[Filter], saved: &[Named]) -> (Chosen, Vec<String>) {
    let mut chosen = Chosen::new();
    let mut lost = Vec::new();
    for item in saved {
        let place = filters.iter().enumerate().find_map(|(i, outer)| match (item.path.as_slice(), &outer.kind) {
            ([name], _) if *name == outer.name => Some((outer, format!("{}{i}", item.kind))),
            ([group, name], FilterKind::Group { filters }) if *group == outer.name => {
                filters.iter().enumerate().find(|(_, inner)| inner.name == *name).map(|(j, inner)| (inner, format!("{}{i}.{j}", item.kind)))
            }
            _ => None,
        });
        let fits = |filter: &Filter| match (&filter.kind, item.kind.as_str()) {
            (FilterKind::CheckBox { .. }, "c") | (FilterKind::TriState { .. }, "t") | (FilterKind::Text { .. }, "x") => true,
            (FilterKind::Select { values, .. }, "s") => item.value.parse::<usize>().is_ok_and(|i| i < values.len()),
            (FilterKind::Sort { values, .. }, "o") => {
                item.value.split_once('-').and_then(|(i, _)| i.parse::<usize>().ok()).is_some_and(|i| i < values.len())
            }
            _ => false,
        };
        match place {
            Some((filter, param)) if fits(filter) && change(&param, &item.value).is_some() => {
                chosen.insert(param, item.value.clone());
            }
            _ => lost.push(item.label()),
        }
    }
    (chosen, lost)
}

macro_rules! icon {
    ($name:literal) => {
        Html::from_already_escaped_const(include_str!(concat!("../assets/icons/", $name, ".svg")))
    };
}

/// The form inside the filter dialog.
pub fn form(filters: &[Filter], chosen: &Chosen) -> Html {
    html! {
        @for (i, filter) in filters.iter().enumerate() {
            @match &filter.kind {
                FilterKind::Group { filters } => {
                    details class="group border-b border-line" open[filters.iter().enumerate().any(|(j, f)| chosen.contains_key(&name(f, i, Some(j))))] {
                        summary class="flex min-h-12 cursor-pointer list-none items-center justify-between text-sm font-medium" { (filter.name) span class="transition-transform group-open:rotate-180" { (icon!("chevron-down")) } }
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
fn control(filter: &Filter, name: &str, chosen: &Chosen) -> Html {
    let value = |default: String| (chosen.get(name).cloned().unwrap_or_else(|| default.clone()), default);
    let pick = |options: Vec<(String, String)>, (value, default): (String, String)| {
        html! {
            label class="flex w-full items-center justify-between gap-4 text-sm" {
                span { (filter.name) }
                select name=(name) data-default=(default) class={ (crate::ui::MENU) " max-w-3/5" } {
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
            let state = match default.as_str() {
                "INCLUDE" => "1",
                "EXCLUDE" => "2",
                _ => "0",
            };
            cycle(3, value(state.into()))
        }
        FilterKind::Select { values, default } => {
            pick(values.iter().enumerate().map(|(i, v)| (i.to_string(), v.clone())).collect(), value(default.to_string()))
        }
        FilterKind::Sort { values, default } => {
            let key = |index: usize, up: bool| format!("{index}-{}", if up { "up" } else { "down" });
            let options = values.iter().enumerate().flat_map(|(i, v)| {
                [(key(i, false), tr!("common-filter-descending", name = v)), (key(i, true), tr!("common-filter-ascending", name = v))]
            });
            let start = default.as_ref().map(|d| key(d.index, d.ascending));
            let none = start.is_none().then(|| (String::new(), tr!("common-filter-default")));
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

    fn list(json: Value) -> Vec<Filter> {
        serde_json::from_value(json).unwrap()
    }

    fn source(genres: &[&str], with_status: bool) -> Vec<Filter> {
        let leaf = |name: &&str| json!({ "__typename": "TriStateFilter", "name": name, "state": "IGNORE" });
        let mut all = vec![json!({ "__typename": "HeaderFilter", "name": "Note" })];
        if with_status {
            all.push(json!({ "__typename": "SelectFilter", "name": "Status", "values": ["Any", "Ongoing", "Completed"], "index": 0 }));
        }
        all.push(json!({ "__typename": "GroupFilter", "name": "Genres", "filters": genres.iter().map(leaf).collect::<Vec<_>>() }));
        list(Value::Array(all))
    }

    #[test]
    fn saved_filters_are_found_again_after_the_source_moved_them() {
        let before = source(&["Action", "Comedy", "Drama"], true);
        let chosen: Chosen = [("s1".into(), "2".into()), ("t2.1".into(), "1".into())].into();
        let named = named(&before, &chosen);
        assert_eq!(named[0].label(), "Status");
        assert_eq!(named[1].label(), "Genres: Comedy");
        // An update put a new genre first.
        let after = source(&["Adventure", "Action", "Comedy", "Drama"], true);
        let (found, lost) = find_again(&after, &named);
        assert_eq!(found, [("s1".to_string(), "2".to_string()), ("t2.2".to_string(), "1".to_string())].into());
        assert!(lost.is_empty());
    }

    #[test]
    fn filters_that_are_gone_are_named() {
        let before = source(&["Action", "Comedy"], true);
        let named = named(&before, &[("s1".into(), "2".into()), ("t2.1".into(), "1".into()), ("t2.0".into(), "2".into())].into());
        // Status and Comedy were removed.
        let (found, lost) = find_again(&source(&["Action"], false), &named);
        assert_eq!(found, [("t1.0".to_string(), "2".to_string())].into());
        assert_eq!(lost, vec!["Status".to_string(), "Genres: Comedy".to_string()]);
        // A choice past the end of a shorter list is lost too.
        let shorter = list(
            json!([{ "__typename": "HeaderFilter", "name": "Note" }, { "__typename": "SelectFilter", "name": "Status", "values": ["Any", "Ongoing"], "index": 0 }]),
        );
        assert_eq!(find_again(&shorter, &named[..1]).1, vec!["Status".to_string()]);
    }

    #[test]
    fn ignores_parameters_that_are_not_filters() {
        for (name, value) in [("q", "text"), ("page", "2"), ("t1.2.3", "1"), ("s1", "x"), ("o1", "3"), ("", ""), ("é1", "1"), ("t", "1")] {
            assert_eq!(change(name, value), None, "{name}");
        }
    }
}

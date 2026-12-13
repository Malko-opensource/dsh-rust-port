use super::{
    inspect::{inspect, Options},
    *,
};
use serde::Serialize;
fn notice(label: &str, n: usize) -> Units {
    units(&format!("\n… ({label}{n} characters)"))
}
fn shortened(mut s: Units, n: usize, label: &str, within: bool) -> Units {
    if s.len() <= n {
        return s;
    }
    let tail = notice(label, n);
    s.truncate(if within {
        n.saturating_sub(tail.len())
    } else {
        n
    });
    if s.last().is_some_and(|c| (0xd800..=0xdbff).contains(c)) {
        s.pop();
    }
    s.extend(tail);
    s
}
fn json<T: Serialize>(v: &T) -> Units {
    units(&serde_json::to_string(v).expect("validated startup metadata"))
}
#[derive(Serialize)]
struct Source<'a> {
    index: usize,
    source: &'a WireText,
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Plugin<'a> {
    id: &'a WireText,
    module: &'a WireText,
    version: &'a WireText,
    state: &'a str,
    missing: &'a [WireText],
    source_index: usize,
}
fn add_snapshot(out: &mut Vec<Units>, snapshot: &StartupComposition) {
    out.extend(
        [
            contract::COMPOSITION,
            contract::PROVIDERS,
            contract::SOURCES,
        ]
        .map(units),
    );
    let [before, middle, end] = contract::OMISSIONS;
    out.push(units(&format!(
        "{before}{}{middle}{}{end}",
        snapshot.omitted_plugins, snapshot.omitted_services
    )));
    out.push(units(contract::MISSING));
    out.extend(snapshot.services.iter().map(json));
    out.push(units(contract::INDEX));
    let mut sources = indexmap::IndexSet::new();
    for row in &snapshot.plugins {
        sources.insert(&row.source);
    }
    for (index, source) in sources.iter().enumerate() {
        out.push(json(&Source { index, source }));
    }
    out.push(units(contract::PLUGINS));
    for row in &snapshot.plugins {
        out.push(json(&Plugin {
            id: &row.id,
            module: &row.module,
            version: &row.version,
            state: row.state,
            missing: &row.missing,
            source_index: sources.get_index_of(&row.source).unwrap(),
        }));
    }
}
impl BackendFailure {
    pub fn inspect_for_report(&self) -> WireText {
        WireText(inspect(
            self,
            Options {
                depth: contract::REPORT_DEPTH,
                array: contract::REPORT_ARRAY,
                string: contract::REPORT_STRING,
                width: contract::REPORT_BREAK,
            },
        ))
    }
    pub fn format_fatal_diagnostic(&self) -> WireText {
        let original = inspect(
            self,
            Options {
                depth: contract::ORIGINAL_DEPTH,
                array: contract::ORIGINAL_ARRAY,
                string: 10000,
                width: 80,
            },
        );
        let mut sections = vec![];
        let mut pending = vec![self.clone()];
        let mut seen = HashSet::new();
        while let Some(v) = pending.pop() {
            let Node::Error(e) = v.node() else {
                continue;
            };
            if !seen.insert(v.id()) {
                continue;
            }
            if let Some(details) = &e.startup {
                if let Some(path) = &details.path {
                    sections.push([units(contract::CONFIGURATION_PREFIX), path.0.clone()].concat());
                }
                let entries = inspect(
                    &details.entries,
                    Options {
                        depth: contract::ENTRY_DEPTH,
                        array: usize::MAX,
                        string: contract::ENTRY_STRING,
                        width: 80,
                    },
                );
                sections.push(units(contract::ENTRIES));
                sections.push(shortened(
                    entries,
                    contract::STARTUP_ENTRY_CHARS,
                    contract::CUT_ENTRIES,
                    false,
                ));
                if let Some(snapshot) = &details.composition {
                    add_snapshot(&mut sections, snapshot);
                } else {
                    sections.push(units(contract::UNAVAILABLE));
                }
            }
            if e.class == "AggregateError" {
                if let Some(a) = &e.errors {
                    let a = v.edge(a);
                    if let Node::Array(items) = a.node() {
                        pending.extend(items.iter().rev().map(|l| a.edge(l)));
                    }
                }
            }
            if let Some(c) = &e.cause {
                pending.push(v.edge(c));
            }
        }
        let original = if sections.is_empty() {
            original
        } else {
            shortened(
                original,
                contract::ORIGINAL_CHARS,
                contract::CUT_ORIGINAL,
                false,
            )
        };
        sections.insert(0, original);
        WireText(shortened(
            sections.join(&10),
            contract::FATAL_CHARS,
            contract::CUT_FATAL,
            true,
        ))
    }
}

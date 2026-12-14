//! Ordered boot rows for the selected desktop-owner WebServer scope.
mod contract;
mod theme;

use crate::profile_condition::Frame;
use crate::profile_tree::truthy;
use serde::Serialize;
use serde_json::{json, Value};
use std::collections::VecDeque;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Placement {
    Head,
    Body,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum IndexInjection {
    Global {
        name: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        value: Option<Value>,
    },
    Script {
        placement: Placement,
        text: String,
    },
    ScriptSrc {
        placement: Placement,
        src: String,
    },
    ScriptPreload {
        src: String,
    },
    Style {
        text: String,
    },
    Html {
        placement: Placement,
        html: String,
    },
}

type Listener<'a> = Box<dyn Fn(&mut Vec<IndexInjection>) -> Result<(), String> + 'a>;

/// Each collection begins with an empty table. A prepended subscriber precedes
/// earlier subscribers; rows pushed by one subscriber keep their original order.
#[derive(Default)]
pub struct IndexListeners<'a>(VecDeque<Listener<'a>>);
impl<'a> IndexListeners<'a> {
    pub fn register(
        &mut self,
        prepend: bool,
        listener: impl Fn(&mut Vec<IndexInjection>) -> Result<(), String> + 'a,
    ) {
        if prepend {
            self.0.push_front(Box::new(listener));
        } else {
            self.0.push_back(Box::new(listener));
        }
    }
    pub fn collect(&self) -> Result<Vec<IndexInjection>, String> {
        let mut rows = Vec::new();
        for listener in &self.0 {
            listener(&mut rows)?;
        }
        Ok(rows)
    }
}

fn global(name: &str, value: Value) -> IndexInjection {
    IndexInjection::Global {
        name: name.into(),
        value: Some(value),
    }
}

pub(crate) fn release() -> Value {
    json!({"version":contract::VERSION,"commit":contract::COMMIT})
}

/// Convert the same owner graph used by packagedImports to the original four boot stages.
pub fn module_rows(graph: &Value) -> Result<Vec<IndexInjection>, String> {
    let batches = graph["batches"]
        .as_array()
        .ok_or("client-modules: missing boot batches")?;
    let mut rows = vec![IndexInjection::Script {
        placement: Placement::Head,
        text: contract::QUEUE.into(),
    }];
    let mut blocking = Vec::new();
    for batch in batches {
        let url = batch["url"]
            .as_str()
            .ok_or("client-modules: missing batch URL")?
            .to_owned();
        match batch["phase"].as_str() {
            Some("application") => rows.push(IndexInjection::ScriptPreload { src: url }),
            Some("bootstrap") => blocking.push(IndexInjection::ScriptSrc {
                placement: Placement::Head,
                src: url,
            }),
            _ => return Err("client-modules: invalid boot batch phase".into()),
        }
    }
    rows.extend(blocking);
    rows.push(global("__DSH_BOOT__", graph.clone()));
    Ok(rows)
}

const WEB: &str = "@deepseek-ai/dsh-host-webserver";
const MODULES: &str = "@deepseek-ai/dsh-client-modules";
const THEME: &str = "@deepseek-ai/dsh-client-ui-theme";
const CONTACT: &str = "@deepseek-ai/dsh-client-ui-settings-account";
const REMOTE_ACCESS: &str = "@deepseek-ai/dsh-api-remote-access";
const TYPERT: &str = "@deepseek-ai/dsh-typert-registry";
const GATEWAY: &str = "@deepseek-ai/dsh-api-gateway";
const REMOTES: &str = "@deepseek-ai/dsh-api-remotes";

const STARTUP: &str = "@deepseek-ai/dsh-web-app/startup";
const WEB_SCOPE: usize = 0;
const TYPERT_SCOPE: usize = 1;
const ACCESS_SCOPE: usize = 2;
const GATEWAY_SCOPE: usize = 3;
const STARTUP_SCOPE: usize = 4;
const CMDLINE_SCOPE: usize = 5;
const LOADER_SCOPE: usize = 6;
const SERVICES: [&str; 7] = [
    "webServer",
    "typert",
    "remoteAccess",
    "typertGateway",
    "webStartup",
    "cmdlineArgs",
    "loader",
];

#[derive(Clone, Copy, Default, PartialEq)]
enum Realm<'a> {
    #[default]
    Root,
    Label(&'a str),
    // Local realm IDs are assigned once per entry, just as the loader creates one LocalRealm per entry.
    Local(usize),
}
type Scopes<'a> = [Realm<'a>; SERVICES.len()];

struct Selected<'a> {
    name: &'a str,
    config: Option<&'a Value>,
    scopes: Scopes<'a>,
    requires: Vec<(usize, Realm<'a>)>,
}

#[derive(Default)]
struct Selection<'a> {
    entries: Vec<Selected<'a>>,
    next_local: usize,
}
impl<'a> Selection<'a> {
    fn visit(
        &mut self,
        rows: &'a [Value],
        wanted: &[&str],
        inherited: Scopes<'a>,
        parent_needs: &[(usize, Realm<'a>)],
        parent_unresolved: bool,
        parent: &Frame<'_>,
    ) -> Result<(), String> {
        for row in rows {
            let frame = parent.child(row);
            let mut unresolved = parent_unresolved;
            match frame.disabled() {
                Some(true) => continue,
                Some(false) => (),
                None => unresolved = true,
            }
            self.next_local += 1;
            let mut scopes = inherited;
            if let Some(value) = row.get("isolate").filter(|v| !v.is_null()) {
                if let Some(map) = value.as_object().filter(|v| !v.contains_key("__jsExpr")) {
                    for (index, key) in SERVICES.iter().enumerate() {
                        match map.get(*key) {
                            Some(Value::String(label)) if !label.is_empty() => {
                                scopes[index] = Realm::Label(label)
                            }
                            Some(Value::Bool(true)) => {
                                scopes[index] = Realm::Local(self.next_local)
                            }
                            Some(_) => unresolved = true,
                            None => (),
                        }
                    }
                } else {
                    unresolved = true;
                }
            }
            // Cordis intercept metadata does not change a service's isolate symbol.
            let mut needs = parent_needs.to_vec();
            if let Some(inject) = row.get("inject").filter(|v| !v.is_null()) {
                let mut add = |name: Option<&str>| {
                    if let Some(key) = SERVICES.iter().position(|s| Some(*s) == name) {
                        needs.push((key, scopes[key]));
                    } else {
                        unresolved = true;
                    }
                };
                match inject {
                    Value::Array(names) => names.iter().for_each(|v| add(v.as_str())),
                    Value::Object(map) => map.keys().for_each(|name| add(Some(name))),
                    _ => unresolved = true,
                }
            }
            if let Some(name) = row["name"].as_str().filter(|n| wanted.contains(n)) {
                if unresolved {
                    return Err(format!("desktop boot: {name} has a binding or condition that requires the plugin loader"));
                }
                let builtins: &[usize] = match name {
                    STARTUP => &[CMDLINE_SCOPE],
                    MODULES => &[LOADER_SCOPE],
                    GATEWAY => &[TYPERT_SCOPE, ACCESS_SCOPE],
                    REMOTES => &[GATEWAY_SCOPE],
                    _ => &[],
                };
                let mut requires = needs.clone();
                requires.extend(builtins.iter().map(|&key| (key, scopes[key])));
                self.entries.push(Selected {
                    name,
                    config: row.get("config").filter(|v| !v.is_null()),
                    scopes,
                    requires,
                });
            }
            if truthy(row.get("group")) {
                if let Some(children) = row["config"].as_array() {
                    self.visit(children, wanted, scopes, &needs, unresolved, &frame)?;
                }
            }
        }
        Ok(())
    }
}

fn selected<'a>(rows: &'a [Value], wanted: &[&str]) -> Result<Vec<Selected<'a>>, String> {
    let mut select = Selection::default();
    select.visit(rows, wanted, [Realm::Root; SERVICES.len()], &[], false, &Frame::desktop())?;
    let mut providers = vec![(CMDLINE_SCOPE, Realm::Root), (LOADER_SCOPE, Realm::Root)];
    // Resolve dependency availability independently of declaration order.
    loop {
        let count = providers.len();
        for entry in &select.entries {
            let key = match entry.name {
                WEB => WEB_SCOPE,
                TYPERT => TYPERT_SCOPE,
                REMOTE_ACCESS => ACCESS_SCOPE,
                GATEWAY => GATEWAY_SCOPE,
                STARTUP => STARTUP_SCOPE,
                _ => continue,
            };
            let binding = (key, entry.scopes[key]);
            if !providers.contains(&binding) && entry.requires.iter().all(|r| providers.contains(r))
            {
                providers.push(binding);
            }
        }
        if providers.len() == count {
            break;
        }
    }
    Ok(select
        .entries
        .into_iter()
        .filter(|e| e.requires.iter().all(|r| providers.contains(r)))
        .collect())
}

pub(crate) fn gateway_stream_services(rows: &[Value]) -> Result<(bool, bool), String> {
    let entries = selected(
        rows,
        &[TYPERT, REMOTE_ACCESS, GATEWAY, REMOTES, STARTUP, WEB],
    )?;
    let root = |name| {
        entries
            .iter()
            .any(|e| e.name == name && e.scopes[GATEWAY_SCOPE] == Realm::Root)
    };
    Ok((root(GATEWAY), root(GATEWAY) && root(REMOTES)))
}

fn contact(rows: &mut Vec<IndexInjection>, config: Option<&Value>) -> Result<(), String> {
    let Some(effective) = crate::plugin_config::active_settings(
        "packages/client/ui-settings-account/src/index.ts", config,
    )? else { return Ok(()) };
    rows.push(global(contract::CONTACT_GLOBAL, json!({
        "contactFormUrl": effective["contactFormUrl"], "contactSource": effective["contactSource"],
    })));
    Ok(())
}

/// Assemble the built-in desktop listeners visible to the authenticated owner.
/// Additional native producers can use IndexListeners. A Node-only inspector
/// endpoint and arbitrary third-party Cordis listeners require their actual owners.
pub fn collect_desktop_owner(rows: &[Value], graph: &Value) -> Result<Vec<IndexInjection>, String> {
    let entries = selected(
        rows,
        &[
            WEB,
            MODULES,
            THEME,
            CONTACT,
            REMOTE_ACCESS,
            STARTUP,
            TYPERT,
            GATEWAY,
        ],
    )?;
    let mut callbacks = IndexListeners::default();
    let mut web = false;
    let mut waiting_for_web = 0;
    let remote = |table: &mut Vec<_>| {
        table.push(global(
            contract::REMOTE_GLOBAL,
            json!({"type":contract::BASELINE,"owner":true}),
        ));
        Ok(())
    };
    for entry in entries {
        if entry.scopes[WEB_SCOPE] != Realm::Root {
            continue;
        }
        match entry.name {
            WEB => {
                web = true;
                for _ in 0..waiting_for_web {
                    callbacks.register(false, remote);
                }
                waiting_for_web = 0;
            }
            REMOTE_ACCESS => {
                if web {
                    callbacks.register(false, remote);
                } else {
                    waiting_for_web += 1;
                }
            }
            MODULES => callbacks.register(false, move |table| {
                table.extend(module_rows(graph)?);
                Ok(())
            }),
            THEME => callbacks.register(true, move |table| theme::append(table, entry.config)),
            CONTACT => callbacks.register(false, move |table| contact(table, entry.config)),
            _ => (),
        }
    }
    if !web {
        return Err("desktop boot: primary webServer is unavailable".into());
    }
    callbacks.collect()
}

#[cfg(test)]
mod tests;

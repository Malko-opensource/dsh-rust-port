use super::{contract, text, BackendFailure, WireText};
use crate::wire::WireMap;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum FiberState {
    #[serde(rename = "pending")]
    Pending,
    #[serde(rename = "loading")]
    Loading,
    #[serde(rename = "active")]
    Active,
    #[serde(rename = "failed")]
    Failed,
    #[serde(rename = "disposed")]
    Disposed,
    #[serde(rename = "unloading")]
    Unloading,
}
impl FiberState {
    pub fn from_code(code: usize) -> Option<Self> {
        let name = contract::STATES.get(code)?;
        serde_json::from_value(serde_json::Value::String((*name).into())).ok()
    }
    fn label(self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Loading => "loading",
            Self::Active => "active",
            Self::Failed => "failed",
            Self::Disposed => "disposed",
            Self::Unloading => "unloading",
        }
    }
}

/// Actual pre-disposal observations. A missing disabled result means its expression threw.
/// Scope IDs denote symbol identity within this single snapshot.
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EntryObservation {
    pub id: WireText,
    pub module: WireText,
    pub source: Option<WireText>,
    pub version: Option<WireText>,
    pub disabled: Option<bool>,
    pub fiber_state: Option<FiberState>,
    pub injections: Vec<InjectionObservation>,
}
#[derive(Clone, Debug, Deserialize)]
pub struct InjectionObservation {
    pub name: WireText,
    pub available: bool,
    pub scope: Option<u64>,
}
#[derive(Clone, Debug, Deserialize)]
pub struct RegistrationObservation {
    pub service: WireText,
    pub scope: u64,
    pub entry: Option<WireText>,
    pub state: FiberState,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StartupComposition {
    pub plugins: Vec<PluginState>,
    pub services: Vec<ServiceState>,
    pub omitted_plugins: usize,
    pub omitted_services: usize,
}
#[derive(Clone, Debug, Serialize)]
pub struct PluginState {
    pub id: WireText,
    pub module: WireText,
    pub version: WireText,
    pub state: &'static str,
    pub source: WireText,
    pub missing: Vec<WireText>,
}
#[derive(Clone, Debug, Serialize)]
pub struct ServiceState {
    pub consumer: WireText,
    pub service: WireText,
    pub providers: Vec<ProviderState>,
}
#[derive(Clone, Debug, Serialize)]
pub struct ProviderState {
    pub entry: WireText,
    pub state: &'static str,
    pub visibility: &'static str,
}

pub fn capture_startup_composition(
    entries: &[EntryObservation],
    registrations: &[RegistrationObservation],
) -> StartupComposition {
    let mut rows: Vec<_> = entries
        .iter()
        .map(|entry| {
            let state = match (entry.disabled, entry.fiber_state) {
                (Some(true), _) => "disabled",
                (Some(false), Some(fiber)) => fiber.label(),
                _ => "failed",
            };
            let mut missing = WireMap::default();
            if state == "pending" {
                // Object.keys(fiber.inject) orders indices numerically. Service availability comes from fiber.ctx.get.
                for injection in &entry.injections {
                    missing.insert(
                        injection.name.clone(),
                        (injection.available, injection.scope),
                    );
                }
            }
            let missing: Vec<_> = missing
                .entries()
                .into_iter()
                .filter(|(_, value)| !value.0)
                .map(|(name, value)| (name.clone(), value.1))
                .collect();
            let unknown = || WireText::from("unknown");
            let row = PluginState {
                id: entry.id.clone(),
                module: entry.module.clone(),
                version: entry
                    .source
                    .as_ref()
                    .and(entry.version.clone())
                    .unwrap_or_else(unknown),
                source: entry.source.clone().unwrap_or_else(unknown),
                state,
                missing: missing.iter().map(|(n, _)| n.clone()).collect(),
            };
            (row, missing)
        })
        .collect();
    rows.sort_by_key(|(row, _)| row.state == "active");
    let mut services = vec![];
    let mut omitted_services = 0;
    for (row, missing) in &rows {
        for (service, scope) in missing {
            if services.len() == contract::SERVICE_CAP {
                omitted_services += 1;
                continue;
            }
            let providers = registrations
                .iter()
                .filter(|r| r.service == *service)
                .map(|r| ProviderState {
                    entry: r.entry.clone().unwrap_or_else(|| WireText::from("unknown")),
                    state: r.state.label(),
                    visibility: if Some(r.scope) == *scope {
                        "same-scope"
                    } else {
                        "other-scope"
                    },
                })
                .collect();
            services.push(ServiceState {
                consumer: row.id.clone(),
                service: service.clone(),
                providers,
            });
        }
    }
    let omitted_plugins = rows.len().saturating_sub(contract::PLUGIN_CAP);
    StartupComposition {
        plugins: rows
            .into_iter()
            .take(contract::PLUGIN_CAP)
            .map(|r| r.0)
            .collect(),
        services,
        omitted_plugins,
        omitted_services,
    }
}

#[derive(Clone, Debug)]
pub struct StartupEntry {
    pub id: WireText,
    pub module: WireText,
    pub required: bool,
    pub fiber_state: Option<u8>,
    pub outcome: StartupOutcome,
}
#[derive(Clone, Debug)]
pub enum StartupOutcome {
    Pending(Vec<WireText>),
    Failed {
        error: BackendFailure,
        phase: Option<WireText>,
    },
}
impl StartupEntry {
    pub(super) fn as_value(&self) -> BackendFailure {
        let outcome = match &self.outcome {
            StartupOutcome::Pending(names) => BackendFailure::object(vec![
                ("kind", text("pending")),
                (
                    "missing",
                    BackendFailure::array(
                        names.iter().cloned().map(BackendFailure::string).collect(),
                    ),
                ),
            ]),
            StartupOutcome::Failed { error, phase } => {
                let mut fields = vec![("kind", text("failed")), ("error", error.clone())];
                if let Some(phase) = phase {
                    fields.push(("phase", BackendFailure::string(phase.clone())));
                }
                BackendFailure::object(fields)
            }
        };
        BackendFailure::object(vec![
            ("id", BackendFailure::string(self.id.clone())),
            ("module", BackendFailure::string(self.module.clone())),
            ("required", BackendFailure::boolean(self.required)),
            (
                "fiberState",
                self.fiber_state
                    .map_or_else(BackendFailure::undefined, |n| {
                        BackendFailure::number(n as f64)
                    }),
            ),
            ("outcome", outcome),
        ])
    }
}

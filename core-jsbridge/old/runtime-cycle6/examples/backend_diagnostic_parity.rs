//! Structured input from the Windows reference harness. No backend or plugins are started here.
use ported_runtime::desktop_backend::error::*;
use ported_runtime::wire::WireText;
use serde::{Deserialize, Serialize};
use serde_json::value::RawValue;
use std::io;
#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
enum Case {
    Json {
        raw: Box<RawValue>,
    },
    Graph {
        values: Vec<Observation>,
        root: usize,
    },
    Startup {
        message: WireText,
        entries: Vec<Entry>,
        path: Option<WireText>,
        live: Option<Live>,
        wrap: bool,
    },
}
#[derive(Deserialize)]
struct Live {
    entries: Vec<EntryObservation>,
    registrations: Vec<RegistrationObservation>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Entry {
    id: WireText,
    module: WireText,
    required: bool,
    fiber_state: Option<u8>,
    outcome: Outcome,
}
#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
enum Outcome {
    Pending {
        missing: Vec<WireText>,
    },
    Failed {
        values: Vec<Observation>,
        root: usize,
        phase: Option<WireText>,
    },
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ResultRow {
    desktop: Option<WireText>,
    desktop_error: Option<&'static str>,
    host: WireText,
    report: WireText,
    wrapped_message: Option<WireText>,
    wrapped_report: Option<WireText>,
    private_diagnostic: Option<WireText>,
    wrap_error: Option<&'static str>,
    composition: Option<StartupComposition>,
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cases: Vec<Case> = serde_json::from_reader(io::stdin().lock())?;
    let mut results = Vec::new();
    for item in cases {
        let mut composition = None;
        let v = match item {
            Case::Json { raw } => BackendFailure::from_json(&raw)?,
            Case::Graph { values, root } => BackendFailure::from_observations(values, root)?,
            Case::Startup {
                message,
                entries,
                path,
                live,
                wrap,
            } => {
                composition =
                    live.map(|o| capture_startup_composition(&o.entries, &o.registrations));
                let mut rows = Vec::new();
                for e in entries {
                    let outcome = match e.outcome {
                        Outcome::Pending { missing } => StartupOutcome::Pending(missing),
                        Outcome::Failed {
                            values,
                            root,
                            phase,
                        } => StartupOutcome::Failed {
                            error: BackendFailure::from_observations(values, root)?,
                            phase,
                        },
                    };
                    rows.push(StartupEntry {
                        id: e.id,
                        module: e.module,
                        required: e.required,
                        fiber_state: e.fiber_state,
                        outcome,
                    });
                }
                let s = BackendFailure::startup(message, rows, path, composition.clone());
                if wrap {
                    BackendFailure::with_cause("Host startup failed", s)
                } else {
                    s
                }
            }
        };
        let (desktop, desktop_error) = match v.try_desktop_message() {
            Ok(v) => (Some(v), None),
            Err(e) => (None, Some(e)),
        };
        let wrapped = BackendFailure::try_host_fatal(v.clone());
        results.push(ResultRow {
            desktop,
            desktop_error,
            host: v.format_fatal_diagnostic(),
            report: v.inspect_for_report(),
            wrapped_message: wrapped.as_ref().ok().map(BackendFailure::desktop_message),
            wrapped_report: wrapped
                .as_ref()
                .ok()
                .map(BackendFailure::inspect_for_report),
            private_diagnostic: wrapped
                .as_ref()
                .ok()
                .and_then(BackendFailure::host_diagnostic),
            wrap_error: wrapped.err(),
            composition,
        });
    }
    serde_json::to_writer(io::stdout().lock(), &results)?;
    Ok(())
}

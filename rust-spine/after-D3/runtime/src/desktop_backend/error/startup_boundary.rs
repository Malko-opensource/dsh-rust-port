//! The original root startup boundary retains its cause and only appends
//! the deepest foreign stack or an aggregate's activation details.
#[path = "startup_boundary_contract.rs"]
mod source;

use super::{units, BackendFailure, ErrorObservation, Node, Units, WireText};
use std::collections::HashSet;

fn activation_details(entry: BackendFailure) -> Result<Units, &'static str> {
    let mut seen = HashSet::new();
    let mut pending = vec![entry];
    let mut pieces = Vec::new();
    while let Some(item) = pending.pop() {
        let Node::Error(error) = item.node() else {
            pieces.push(item.try_desktop_message()?.0);
            continue;
        };
        if !seen.insert(item.id()) {
            continue;
        }
        pieces.push(error.stack.as_ref().unwrap_or(&error.message).0.clone());
        if error.class == "AggregateError" {
            if let Some(errors) = &error.errors {
                let values = item.edge(errors);
                if let Node::Array(children) = values.node() {
                    pending.extend(children.iter().rev().map(|member| values.edge(member)));
                }
            }
        }
        if let Some(cause) = &error.cause {
            pending.push(item.edge(cause));
        }
    }
    Ok(pieces.join(&10))
}

fn message(bin: &str, stage: &str, cause: &BackendFailure) -> Result<WireText, &'static str> {
    let detail = match cause.node() {
        Node::Error(error) => error.message.clone(),
        _ => cause.try_desktop_message()?,
    };
    let mut full = units(&format!("{bin}: {stage}: "));
    full.extend(detail.0);
    let mut leaf = cause.clone();
    let mut seen = HashSet::new();
    while let Node::Error(error) = leaf.node() {
        let Some(cause) = &error.cause else {
            break;
        };
        if !seen.insert(leaf.id()) {
            break;
        }
        leaf = leaf.edge(cause);
    }
    if let Node::Error(error) = leaf.node() {
        if error.class == "AggregateError" {
            full.push(10);
            full.extend_from_slice(&error.stack.as_ref().unwrap_or(&error.message).0);
            full.push(10);
            if let Some(errors) = &error.errors {
                let values = leaf.edge(errors);
                if let Node::Array(children) = values.node() {
                    let details = children
                        .iter()
                        .map(|member| activation_details(values.edge(member)))
                        .collect::<Result<Vec<_>, _>>()?;
                    full.extend(details.join(&10));
                }
            }
        } else if leaf.id() != cause.id() {
            full.push(10);
            full.extend_from_slice(&error.stack.as_ref().unwrap_or(&error.message).0);
        }
    }
    Ok(WireText(full))
}

fn wrap(bin: &str, stage: &str, cause: BackendFailure) -> BackendFailure {
    if matches!(cause.node(), Node::Error(error) if error.class == "StartupError") {
        return cause;
    }
    let message = match message(bin, stage, &cause) {
        Ok(message) => message,
        Err(failure) => return BackendFailure::error(failure),
    };
    BackendFailure::observed(ErrorObservation {
        class: "Error".into(),
        name: "Error".into(),
        message,
        stack: None,
        cause: Some(cause),
        properties: Vec::new(),
    })
}

impl BackendFailure {
    pub fn boot_plugin_failure(bin: &str, cause: Self) -> Self {
        wrap(bin, source::PLUGIN_FAILURE, cause)
    }

    pub fn boot_preparation_failure(bin: &str, cause: Self) -> Self {
        wrap(bin, source::PREPARATION_FAILURE, cause)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retained_boot_cause_distinguishes_its_original_phase() {
        let inner = BackendFailure::observed(ErrorObservation {
            class: "Error".into(),
            name: "Error".into(),
            message: "inner".into(),
            stack: Some("provider stack".into()),
            cause: None,
            properties: Vec::new(),
        });
        let error = BackendFailure::boot_plugin_failure(
            "dsh",
            BackendFailure::with_cause("outer", inner.clone()),
        );
        assert_eq!(
            error.message_string(),
            "dsh: plugin tree failed to load: outer\nprovider stack"
        );
        assert_eq!(
            BackendFailure::boot_preparation_failure("dsh", inner.clone()).message_string(),
            "dsh: host preparation failed: inner"
        );
        let aggregate = BackendFailure::aggregate("collect", vec![inner.clone(), inner]);
        assert_eq!(
            BackendFailure::boot_plugin_failure("dsh", aggregate).message_string(),
            "dsh: plugin tree failed to load: collect\ncollect\nprovider stack\nprovider stack"
        );
        let audit = BackendFailure::startup("required entry".into(), Vec::new(), None, None);
        assert!(BackendFailure::boot_plugin_failure("dsh", audit.clone()).same_value(&audit));
    }
}

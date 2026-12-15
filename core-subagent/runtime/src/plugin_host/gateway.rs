//! Unary Remote dispatch to a service's bridge for hosts that serve the
//! gateway themselves (packages/api/gateway/src/index.ts, the part a unary
//! `/api` call goes through: exact arguments, JSON boundary validation, the
//! `agent` lookup, the call, and `rpcFailure`).
//!
//! The route table holds the Remote methods that only a plugin bridge
//! serves; their descriptors come from the generated owner declarations
//! (`app/src/gateway/remotes/owners/*.js`). A method's own failure is
//! `gateway/internal` with the thrown message, as `rpcFailure` maps a value
//! that is not a RemoteError.
use super::remote_error::RemoteError;
use super::Context;
use serde_json::{json, Value};

/// Where one wire field comes from.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Source {
    /// The `agent` lookup provider (`agents.get(sessionId)`), wire string.
    Agent,
    /// A JSON value checked by its strict codec.
    Json(fn(&Value) -> bool),
}

struct Parameter {
    wire: &'static str,
    source: Source,
}

/// One Remote method served through `ctx.bridge(service).call(method, args)`.
struct Route {
    service: &'static str,
    method: &'static str,
    parameters: &'static [Parameter],
    /// The method returns `void`: a success carries no value.
    void: bool,
}

const ROUTES: &[Route] = &[
    // packages/team/agent-team/src/index.ts `@Remote setEnabled(agent, enabled, signal?)`.
    Route {
        service: "agentTeams",
        method: "setEnabled",
        parameters: &[
            Parameter { wire: "agentId", source: Source::Agent },
            Parameter { wire: "enabled", source: Source::Json(Value::is_boolean) },
        ],
        void: true,
    },
];

/// Whether `endpoint` (`<namespace>/<method>`) is one of these routes.
pub fn serves(endpoint: &str) -> bool {
    route(endpoint).is_some()
}

fn route(endpoint: &str) -> Option<&'static Route> {
    let (service, method) = endpoint.split_once('/')?;
    ROUTES.iter().find(|route| route.service == service && route.method == method)
}

/// `TypertGatewayError(code, endpoint, message, { field })`.
fn gateway_error(code: &str, endpoint: &str, message: &str, field: Option<&str>) -> RemoteError {
    let mut details = json!({ "endpoint": endpoint });
    if let Some(field) = field {
        details["field"] = field.into();
    }
    RemoteError::new(code, format!("typert gateway: {endpoint}: {message}"), details)
}

fn unavailable(endpoint: &str) -> RemoteError {
    gateway_error("gateway/invocation-unavailable", endpoint, "no active Remote method exports this endpoint", None)
}

/// Call `endpoint` with its wire `args` object on behalf of `ctx` (the
/// root that serves the Remote). The returned value is the method's result,
/// `None` for a `void` method (`{ ok: true }` with no `value` on the wire).
pub async fn call(ctx: &Context, endpoint: &str, args: &Value) -> Result<Option<Value>, RemoteError> {
    crate::debug_assert_host_thread!();
    let Some(route) = route(endpoint) else { return Err(unavailable(endpoint)) };
    // A Remote method is exported only while its service is active.
    let Some(bridge) = ctx.bridge(route.service) else { return Err(unavailable(endpoint)) };
    // assertExactArguments.
    let Some(fields) = args.as_object() else {
        return Err(gateway_error("gateway/arguments-invalid", endpoint, "args must be a plain object", None));
    };
    let missing: Vec<String> = route
        .parameters
        .iter()
        .filter(|parameter| !fields.contains_key(parameter.wire))
        .map(|parameter| json!(parameter.wire).to_string())
        .collect();
    let extra: Vec<String> = fields
        .keys()
        .filter(|key| !route.parameters.iter().any(|parameter| parameter.wire == key.as_str()))
        .map(|key| json!(key).to_string())
        .collect();
    if !missing.is_empty() || !extra.is_empty() {
        let mut clauses = Vec::new();
        if !missing.is_empty() {
            clauses.push(format!("missing {}", missing.join(", ")));
        }
        if !extra.is_empty() {
            clauses.push(format!("unexpected {}", extra.join(", ")));
        }
        return Err(gateway_error(
            "gateway/arguments-invalid",
            endpoint,
            &format!("args fields do not match the descriptor: {}", clauses.join("; ")),
            None,
        ));
    }
    // validateArguments: JSON fields through their codecs.
    for parameter in route.parameters {
        if let Source::Json(valid) = parameter.source {
            if !valid(&fields[parameter.wire]) {
                return Err(input_invalid(endpoint, parameter.wire));
            }
        }
    }
    // Lookups resolve after validation; the method receives the identity.
    let mut positional = Vec::with_capacity(route.parameters.len());
    for parameter in route.parameters {
        let value = &fields[parameter.wire];
        if parameter.source == Source::Agent {
            let Some(id) = value.as_str() else { return Err(input_invalid(endpoint, parameter.wire)) };
            let Some(agents) = ctx.get::<crate::plugins::agent_loop::Agents>("agents") else {
                return Err(gateway_error(
                    "gateway/lookup-unavailable",
                    endpoint,
                    "lookup provider \"agent\" is unavailable",
                    Some(parameter.wire),
                ));
            };
            if agents.get(id).is_none() {
                return Err(gateway_error(
                    "gateway/lookup-not-found",
                    endpoint,
                    "lookup provider \"agent\" did not resolve the requested identity",
                    Some(parameter.wire),
                ));
            }
        }
        positional.push(value.clone());
    }
    let value = bridge
        .call(ctx.clone(), route.method.to_owned(), positional)
        .await
        .map_err(|message| RemoteError::new("gateway/internal", message, json!({})))?;
    Ok((!route.void).then_some(value))
}

/// The unary result packet: `{ ok: true, value }`, without `value` for a
/// `void` method (the client's `z.void()` codec refuses `null`).
pub fn success_packet(value: Option<Value>) -> Value {
    match value {
        Some(value) => json!({ "ok": true, "value": value }),
        None => json!({ "ok": true }),
    }
}

fn input_invalid(endpoint: &str, field: &str) -> RemoteError {
    gateway_error(
        "gateway/input-invalid",
        endpoint,
        &format!("wire field {} failed boundary validation", json!(field)),
        Some(field),
    )
}

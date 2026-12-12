use crate::wire_json::JsonRef;
use crate::native_predicates::{PredicateError, kind_in, field, required_field, text_is, every};

/// A projection keeps absent/undefined distinct from null and leaves unchanged
/// source objects as borrowed arena nodes. New object fields use source order.
pub enum Projection<'a> {
    Undefined, Null, Bool(bool), Number(f64), Text(&'static [u16]),
    Borrowed(JsonRef<'a>), Array(Vec<Self>), Object(Vec<(&'static str, Self)>),
}
impl<'a> Projection<'a> {
    fn borrow(value: Option<JsonRef<'a>>) -> Self {
        value.map_or(Self::Undefined,Self::Borrowed)
    }
}
fn truthy(value: Option<JsonRef<'_>>) -> bool {
    use crate::wire::JsonKind;
    match value.map(JsonRef::kind) {
        None | Some(JsonKind::Null) => false,
        Some(JsonKind::Bool) => value.and_then(JsonRef::boolean) == Some(true),
        Some(JsonKind::Number) => value.and_then(JsonRef::number).is_some_and(|n| n != 0.0 && !n.is_nan()),
        Some(JsonKind::Text) => value.and_then(JsonRef::text).is_some_and(|s| !s.0.is_empty()),
        Some(JsonKind::Array | JsonKind::Object) => true,
    }
}
type Predicate = for<'a> fn(Option<JsonRef<'a>>) -> Result<bool,PredicateError>;

fn array_every(value: Option<JsonRef<'_>>, f: Predicate) -> Result<bool,PredicateError> {
    every(value,|v|f(Some(v)))
}
fn array_some(value: Option<JsonRef<'_>>, f: Predicate) -> Result<bool,PredicateError> {
    for v in value.and_then(JsonRef::items).expect("verified array") { if f(Some(v))? { return Ok(true); } }
    Ok(false)
}
fn array_filter<'a>(value: Option<JsonRef<'a>>, f: Predicate) -> Result<Vec<Projection<'a>>,PredicateError> {
    let mut out = Vec::new();
    for v in value.and_then(JsonRef::items).expect("verified array") {
        if f(Some(v))? { out.push(Projection::Borrowed(v)); }
    }
    Ok(out)
}
fn array_find<'a>(value: Option<JsonRef<'a>>, f: Predicate) -> Result<Option<JsonRef<'a>>,PredicateError> {
    for v in value.and_then(JsonRef::items).expect("verified array") { if f(Some(v))? { return Ok(Some(v)); } }
    Ok(None)
}

pub mod port_packages_21a8ad309533;
pub mod port_collect_0b257686ec44;
pub mod port_changes_1247342155fa;
pub mod port_state_fedb24ae241e;
pub mod port_tunnel_protocol_ef7581a6b8cd;
pub mod port_fork_registry_6c089e878690;
pub mod port_owner_persistence_8babed3ec212;
pub mod port_viewer_dispatch_114b07ff458d;
pub mod port_presentation_276090e809d6;
pub mod port_diff_88dd40bbbdff;
pub mod port_translate_1feb81815636;
pub mod port_client_dcf93315b355;
pub mod port_identity_df920718672e;
pub mod port_tsdown_plugin_1ceb7d1eb52e;

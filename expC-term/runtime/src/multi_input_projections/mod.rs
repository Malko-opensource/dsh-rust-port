pub use crate::predicate_consumers::Projection;
use crate::native_predicates::{PredicateError,kind_in,text_is,field,required_field,every};
use crate::wire::JsonKind;
use crate::wire_json::JsonRef;

fn borrowed(value:Option<JsonRef<'_>>) -> Projection<'_> {
    value.map_or(Projection::Undefined,Projection::Borrowed)
}
fn truthy(value:Option<JsonRef<'_>>) -> bool {
    match value.map(JsonRef::kind) {
        None | Some(JsonKind::Null) => false,
        Some(JsonKind::Bool) => value.and_then(JsonRef::boolean)==Some(true),
        Some(JsonKind::Text) => value.and_then(JsonRef::text).is_some_and(|s| !s.0.is_empty()),
        Some(JsonKind::Number) => value.and_then(JsonRef::number).is_some_and(|n| n!=0.0 && !n.is_nan()),
        Some(JsonKind::Array | JsonKind::Object) => true,
    }
}

pub mod port_index_59c8742e1990;
pub mod port_config_34b494fe9340;
pub mod port_spill_08c0ea3e836a;
pub mod port_resolver_82b1bc605dac;
pub mod port_index_bb684124678f;
pub mod port_migration_7bccf7a937d9;

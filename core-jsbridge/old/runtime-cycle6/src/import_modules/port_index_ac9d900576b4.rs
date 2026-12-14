//! Source bindings mapped to their existing native definitions.
#![allow(non_snake_case, unused_imports)]
pub fn C_OFFICIAL_CONNECTOR_CATALOG(realm:&mut crate::data_values::Modules) -> crate::data_values::Value {
    realm.load("packages/util/official-bundles/src/catalog.generated.ts").expect("generated module")["OFFICIAL_CONNECTOR_CATALOG"].clone()
}
pub fn C_OFFICIAL_ON_DEMAND_CATALOG(realm:&mut crate::data_values::Modules) -> crate::data_values::Value {
    realm.load("packages/util/official-bundles/src/catalog.generated.ts").expect("generated module")["OFFICIAL_ON_DEMAND_CATALOG"].clone()
}
pub use crate::wire_records::port_bundles_2bab6dcd6810::T_ProfileTemplate as T_ProfileTemplate;

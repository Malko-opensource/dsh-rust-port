//! Pinned ECMAScript data module. Mutable exports belong to the caller's module realm.
#![allow(non_snake_case, unused_imports)]
use crate::data_values::{Declaration as D, Modules, Value};
pub static DECLARATIONS: crate::data_values::Declarations = &[
    ("DSH_ROOT", true, false, D::Units(crate::scalar_declarations::port_paths_dd46e22dd433::C_DSH_ROOT)),
    ("DSH_HOME", true, false, D::Text("/dsh/home")),
    ("DSH_NODE_MODULES", true, false, D::Text("/dsh/node_modules")),
    ("DSH_CONFIG", true, false, D::Text("/dsh/config")),
    ("DSH_WORKSPACE", true, false, D::Text("/dsh/workspace")),
    ("DSH_TMP", true, false, D::Text("/dsh/tmp")),
];
pub fn C_DSH_ROOT(realm: &mut Modules) -> Value {
    realm.load("packages/experimental/webworker-runtime/src/storage/paths.ts").expect("generated data module")["DSH_ROOT"].clone()
}
pub fn C_DSH_HOME(realm: &mut Modules) -> Value {
    realm.load("packages/experimental/webworker-runtime/src/storage/paths.ts").expect("generated data module")["DSH_HOME"].clone()
}
pub fn C_DSH_NODE_MODULES(realm: &mut Modules) -> Value {
    realm.load("packages/experimental/webworker-runtime/src/storage/paths.ts").expect("generated data module")["DSH_NODE_MODULES"].clone()
}
pub fn C_DSH_CONFIG(realm: &mut Modules) -> Value {
    realm.load("packages/experimental/webworker-runtime/src/storage/paths.ts").expect("generated data module")["DSH_CONFIG"].clone()
}
pub fn C_DSH_WORKSPACE(realm: &mut Modules) -> Value {
    realm.load("packages/experimental/webworker-runtime/src/storage/paths.ts").expect("generated data module")["DSH_WORKSPACE"].clone()
}
pub fn C_DSH_TMP(realm: &mut Modules) -> Value {
    realm.load("packages/experimental/webworker-runtime/src/storage/paths.ts").expect("generated data module")["DSH_TMP"].clone()
}

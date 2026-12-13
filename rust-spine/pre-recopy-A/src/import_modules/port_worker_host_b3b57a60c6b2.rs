//! Source bindings mapped to their existing native definitions.
#![allow(non_snake_case, unused_imports)]
pub fn C_DEFAULT_ROOT(realm:&mut crate::data_values::Modules) -> crate::data_values::Value {
    realm.load("packages/experimental/webworker-runtime/src/image-layout.ts").expect("generated module")["DEFAULT_ROOT"].clone()
}
pub use crate::scalar_declarations::port_worker_host_b3b57a60c6b2::C_DEFAULT_PORT as C_DEFAULT_PORT;
pub(crate) mod imports {
    pub fn C_DEFAULT_ROOT(realm:&mut crate::data_values::Modules) -> crate::data_values::Value {
        realm.load("packages/experimental/webworker-runtime/src/image-layout.ts").expect("generated module")["DEFAULT_ROOT"].clone()
    }
    pub fn C_IMAGE_EMPTY_DIRECTORIES(realm:&mut crate::data_values::Modules) -> crate::data_values::Value {
        realm.load("packages/experimental/webworker-runtime/src/image-layout.ts").expect("generated module")["IMAGE_EMPTY_DIRECTORIES"].clone()
    }
    pub fn C_IMAGE_HOME_DIRECTORY(realm:&mut crate::data_values::Modules) -> crate::data_values::Value {
        realm.load("packages/experimental/webworker-runtime/src/image-layout.ts").expect("generated module")["IMAGE_HOME_DIRECTORY"].clone()
    }
    pub fn C_IMAGE_MANIFEST_PATH(realm:&mut crate::data_values::Modules) -> crate::data_values::Value {
        realm.load("packages/experimental/webworker-runtime/src/image-layout.ts").expect("generated module")["IMAGE_MANIFEST_PATH"].clone()
    }
    pub fn C_LOWERING_VERSION(realm:&mut crate::data_values::Modules) -> crate::data_values::Value {
        realm.load("packages/experimental/webworker-runtime/src/image-layout.ts").expect("generated module")["LOWERING_VERSION"].clone()
    }
}

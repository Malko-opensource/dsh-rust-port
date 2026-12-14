//! Source bindings mapped to their existing native definitions.
#![allow(non_snake_case, unused_imports)]
pub fn C_MODULE_PROXIES(realm:&mut crate::data_values::Modules) -> crate::data_values::Value {
    realm.load("packages/experimental/webworker-runtime/src/module-proxies.ts").expect("generated module")["MODULE_PROXIES"].clone()
}
pub fn C_MODULE_PROXY_PREFIXES(realm:&mut crate::data_values::Modules) -> crate::data_values::Value {
    realm.load("packages/experimental/webworker-runtime/src/module-proxies.ts").expect("generated module")["MODULE_PROXY_PREFIXES"].clone()
}
pub fn C_REPLACED_EXTERNAL_PACKAGES(realm:&mut crate::data_values::Modules) -> crate::data_values::Value {
    realm.load("packages/experimental/webworker-runtime/src/node/external_packages/replaced-externals.ts").expect("generated module")["REPLACED_EXTERNAL_PACKAGES"].clone()
}
pub use crate::scalar_declarations::port_tunnel_6918ab8007be::C_API_PREFIX as C_API_PREFIX;
pub use crate::scalar_declarations::port_tunnel_6918ab8007be::C_SYNTHETIC_HOST as C_SYNTHETIC_HOST;
pub fn C_DEFAULT_ROOT(realm:&mut crate::data_values::Modules) -> crate::data_values::Value {
    realm.load("packages/experimental/webworker-runtime/src/image-layout.ts").expect("generated module")["DEFAULT_ROOT"].clone()
}
pub fn C_IMAGE_EMPTY_DIRECTORIES(realm:&mut crate::data_values::Modules) -> crate::data_values::Value {
    realm.load("packages/experimental/webworker-runtime/src/image-layout.ts").expect("generated module")["IMAGE_EMPTY_DIRECTORIES"].clone()
}
pub fn C_IMAGE_FILE_NAME(realm:&mut crate::data_values::Modules) -> crate::data_values::Value {
    realm.load("packages/experimental/webworker-runtime/src/image-layout.ts").expect("generated module")["IMAGE_FILE_NAME"].clone()
}
pub fn C_IMAGE_HOME_DIRECTORY(realm:&mut crate::data_values::Modules) -> crate::data_values::Value {
    realm.load("packages/experimental/webworker-runtime/src/image-layout.ts").expect("generated module")["IMAGE_HOME_DIRECTORY"].clone()
}
pub fn C_IMAGE_LAZY_DIRECTORY(realm:&mut crate::data_values::Modules) -> crate::data_values::Value {
    realm.load("packages/experimental/webworker-runtime/src/image-layout.ts").expect("generated module")["IMAGE_LAZY_DIRECTORY"].clone()
}
pub fn C_IMAGE_MANIFEST_PATH(realm:&mut crate::data_values::Modules) -> crate::data_values::Value {
    realm.load("packages/experimental/webworker-runtime/src/image-layout.ts").expect("generated module")["IMAGE_MANIFEST_PATH"].clone()
}
pub fn C_IMAGE_OVERLAY_DIRECTORIES(realm:&mut crate::data_values::Modules) -> crate::data_values::Value {
    realm.load("packages/experimental/webworker-runtime/src/image-layout.ts").expect("generated module")["IMAGE_OVERLAY_DIRECTORIES"].clone()
}
pub fn C_LOWERING_VERSION(realm:&mut crate::data_values::Modules) -> crate::data_values::Value {
    realm.load("packages/experimental/webworker-runtime/src/image-layout.ts").expect("generated module")["LOWERING_VERSION"].clone()
}
pub fn C_PLATFORM_ENTRY_CONFIG(realm:&mut crate::data_values::Modules) -> crate::data_values::Value {
    realm.load("packages/experimental/webworker-runtime/src/image-layout.ts").expect("generated module")["PLATFORM_ENTRY_CONFIG"].clone()
}
pub fn C_WRAPPER_PARAMS(realm:&mut crate::data_values::Modules) -> crate::data_values::Value {
    realm.load("packages/experimental/webworker-runtime/src/image-layout.ts").expect("generated module")["WRAPPER_PARAMS"].clone()
}
pub use crate::scalar_declarations::port_fixture_manifest_d72cdad2aea0::C_PREVIEW_FIXTURE_MANIFEST_FILE as C_PREVIEW_FIXTURE_MANIFEST_FILE;
pub use crate::scalar_declarations::port_fixture_manifest_d72cdad2aea0::C_PREVIEW_FIXTURE_MANIFEST_VERSION as C_PREVIEW_FIXTURE_MANIFEST_VERSION;
pub use crate::public_types::port_als_runtime_87759757307a::T_AlsSnapshot as T_AlsSnapshot;
pub use crate::wire_records::port_frames_36d5da625e5c::T_TunnelAbortFrame as T_TunnelAbortFrame;
pub use crate::wire_records::port_frames_36d5da625e5c::T_TunnelRequestId as T_TunnelRequestId;
pub use crate::wire_records::port_frames_36d5da625e5c::T_TunnelResponseEndFrame as T_TunnelResponseEndFrame;
pub use crate::wire_records::port_frames_36d5da625e5c::T_TunnelResponseErrorFrame as T_TunnelResponseErrorFrame;
pub use crate::wire_records::port_frames_36d5da625e5c::T_TunnelResponseHeadFrame as T_TunnelResponseHeadFrame;
pub use crate::wire_records::port_frames_36d5da625e5c::T_TunnelStreamEndFrame as T_TunnelStreamEndFrame;
pub use crate::wire_records::port_frames_36d5da625e5c::T_TunnelStreamUplinkEndFrame as T_TunnelStreamUplinkEndFrame;
pub use crate::public_types::port_module_loader_f975b5c9dec4::T_Resolution as T_Resolution;
pub use crate::public_types::port_module_loader_f975b5c9dec4::T_StaticModuleFactory as T_StaticModuleFactory;
pub use crate::public_types::port_synthetic_http_bd7834b66fe6::T_RequestListener as T_RequestListener;
pub use crate::wire_records::port_transform_e6574f435336::T_LoweredModule as T_LoweredModule;
pub use crate::wire_records::port_process_5aae0a240db2::T_ProcessShimOptions as T_ProcessShimOptions;
pub use crate::wire_records::port_image_manifest_c7de8a1be0c1::T_ImageLazyArchive as T_ImageLazyArchive;
pub use crate::wire_records::port_image_manifest_c7de8a1be0c1::T_ImageLazyFile as T_ImageLazyFile;
pub use crate::wire_records::port_image_manifest_c7de8a1be0c1::T_ImageManifest as T_ImageManifest;
pub use crate::wire_records::port_fixture_manifest_d72cdad2aea0::T_PreviewFixtureManifest as T_PreviewFixtureManifest;
pub use crate::wire_records::port_fixture_manifest_d72cdad2aea0::T_PreviewFixtureManifestEntry as T_PreviewFixtureManifestEntry;
pub use crate::wire_records::port_fixture_manifest_d72cdad2aea0::T_PreviewLink as T_PreviewLink;
pub use crate::wire_records::port_types_a5c1f22c0221::T_VfsDeferredFile as T_VfsDeferredFile;
pub use crate::contracts::port_types_a5c1f22c0221::T_VfsEncoding as T_VfsEncoding;
pub use crate::public_types::port_types_a5c1f22c0221::T_VfsReadOptions as T_VfsReadOptions;
pub use crate::wire_records::port_types_a5c1f22c0221::T_VfsWriteOptions as T_VfsWriteOptions;

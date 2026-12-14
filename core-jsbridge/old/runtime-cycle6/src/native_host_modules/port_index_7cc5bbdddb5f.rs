#![allow(non_snake_case,non_camel_case_types,unused_parens,unused_variables,clippy::needless_return)]
pub struct Module {
    k_HOST_BRIDGE_CAPABILITIES: crate::public_types::ReadonlyArray<crate::public_types::port_observation_a03fa3b7de88::T_InspectorSourceCapability>,
}
impl Module { pub fn initialize() -> Self { Self {
    k_HOST_BRIDGE_CAPABILITIES: { let mut slots=Vec::new(); if let crate::public_types::MaybeUndefined::Value(item) = crate::native_host_modules::port_runtime_3fef8f2e527a::f_runtimeBridgeCapability(crate::wire::WireText(vec![])) { slots.push(crate::public_types::MaybeMissing::Present(item)); } if let crate::public_types::MaybeUndefined::Value(item) = crate::native_host_modules::port_console_903a6acd6425::f_consoleBridgeCapability() { slots.push(crate::public_types::MaybeMissing::Present(item)); } if let crate::public_types::MaybeUndefined::Value(item) = crate::native_host_modules::port_sources_a80d52679fec::f_sourcesBridgeCapability(false) { slots.push(crate::public_types::MaybeMissing::Present(item)); } if let crate::public_types::MaybeUndefined::Value(item) = crate::native_host_modules::port_debugger_8f10be7606b1::f_debuggerBridgeCapability() { slots.push(crate::public_types::MaybeMissing::Present(item)); } if let crate::public_types::MaybeUndefined::Value(item) = crate::native_host_modules::port_profiler_9c6c1072c6aa::f_profilerBridgeCapability() { slots.push(crate::public_types::MaybeMissing::Present(item)); } if let crate::public_types::MaybeUndefined::Value(item) = crate::native_host_modules::port_heap_profiler_6e6bb72e5f4d::f_heapProfilerBridgeCapability() { slots.push(crate::public_types::MaybeMissing::Present(item)); } crate::public_types::ReadonlyArray::new(slots) },
} } }
pub fn f_bridgeCapabilities(realm: &Module, arg0: crate::wire::WireText, arg1: bool) -> crate::public_types::ReadonlyArray<crate::public_types::port_observation_a03fa3b7de88::T_InspectorSourceCapability> {
    return realm.k_HOST_BRIDGE_CAPABILITIES.clone();
}

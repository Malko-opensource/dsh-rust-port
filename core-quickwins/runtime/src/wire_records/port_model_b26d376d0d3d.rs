#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(T_TypertFace, V0 => "host", V1 => "client");
pub type T_TypeNodeId = WireText;
pub type T_SymbolId = WireText;
crate::wire_choices!(T_KeywordTypeName, V0 => "any", V1 => "bigint", V2 => "boolean", V3 => "never", V4 => "number", V5 => "object", V6 => "string", V7 => "symbol", V8 => "undefined", V9 => "unknown", V10 => "void");
crate::wire_choices!(T_TypeOperatorName, V0 => "keyof", V1 => "readonly", V2 => "unique");
crate::named_wire_record!(T_SourceLocation {
    #[serde(rename = "file", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_file: WireText,
    #[serde(rename = "line", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_line: WireNumber,
    #[serde(rename = "column", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_column: WireNumber,
});
crate::named_wire_record!(T_ExportModel {
    #[serde(rename = "subpath", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_subpath: WireText,
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
    #[serde(rename = "symbol", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_symbol: T_SymbolId,
    #[serde(rename = "aliases", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_aliases: Vec<WireText>,
});
crate::named_wire_record!(T_JsDocTagModel {
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
    #[serde(rename = "argument", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_argument: MaybeMissing<WireText>,
    #[serde(rename = "comment", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_comment: MaybeMissing<WireText>,
    #[serde(rename = "text", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_text: WireText,
});
crate::named_wire_record!(T_DocumentationModel {
    #[serde(rename = "description", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_description: MaybeMissing<WireText>,
    #[serde(rename = "summary", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_summary: MaybeMissing<WireText>,
    #[serde(rename = "tags", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_tags: Vec<T_JsDocTagModel>,
    #[serde(rename = "jsDoc", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_jsDoc: MaybeMissing<WireText>,
});
crate::named_wire_record!(T_ServiceModel {
    #[serde(rename = "description", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_description: MaybeMissing<WireText>,
    #[serde(rename = "summary", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_summary: MaybeMissing<WireText>,
    #[serde(rename = "tags", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_tags: Vec<T_JsDocTagModel>,
    #[serde(rename = "jsDoc", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_jsDoc: MaybeMissing<WireText>,
    #[serde(rename = "key", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_key: WireText,
    #[serde(rename = "symbol", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_symbol: T_SymbolId,
    #[serde(rename = "export", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_export: T_ExportModel,
    #[serde(rename = "members", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_members: Vec<WireText>,
    #[serde(rename = "location", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_location: T_SourceLocation,
});
crate::named_wire_record!(T_EventModel {
    #[serde(rename = "description", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_description: MaybeMissing<WireText>,
    #[serde(rename = "summary", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_summary: MaybeMissing<WireText>,
    #[serde(rename = "tags", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_tags: Vec<T_JsDocTagModel>,
    #[serde(rename = "jsDoc", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_jsDoc: MaybeMissing<WireText>,
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
    #[serde(rename = "signature", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_signature: T_TypeNodeId,
    #[serde(rename = "text", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_text: WireText,
    #[serde(rename = "mode", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_mode: MaybeMissing<WireText>,
    #[serde(rename = "location", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_location: T_SourceLocation,
});
crate::wire_choices!(N_13_T_ObjectModel_f_passing, V0 => "reference");
crate::named_wire_record!(T_ObjectModel {
    #[serde(rename = "description", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_description: MaybeMissing<WireText>,
    #[serde(rename = "summary", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_summary: MaybeMissing<WireText>,
    #[serde(rename = "tags", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_tags: Vec<T_JsDocTagModel>,
    #[serde(rename = "jsDoc", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_jsDoc: MaybeMissing<WireText>,
    #[serde(rename = "export", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_export: T_ExportModel,
    #[serde(rename = "symbol", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_symbol: T_SymbolId,
    #[serde(rename = "passing", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_passing: N_13_T_ObjectModel_f_passing,
});
crate::named_wire_record!(T_SchemaModel {
    #[serde(rename = "description", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_description: MaybeMissing<WireText>,
    #[serde(rename = "summary", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_summary: MaybeMissing<WireText>,
    #[serde(rename = "tags", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_tags: Vec<T_JsDocTagModel>,
    #[serde(rename = "jsDoc", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_jsDoc: MaybeMissing<WireText>,
    #[serde(rename = "export", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_export: T_ExportModel,
    #[serde(rename = "symbol", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_symbol: T_SymbolId,
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: T_TypeNodeId,
});
crate::named_wire_record!(T_RemoteTypeImportModel {
    #[serde(rename = "symbol", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_symbol: T_SymbolId,
    #[serde(rename = "specifier", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_specifier: WireText,
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
});
crate::named_wire_record!(T_RemoteBoundaryModel {
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: T_TypeNodeId,
    #[serde(rename = "codecType", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_codecType: T_TypeNodeId,
    #[serde(rename = "acceptsUndefined", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_acceptsUndefined: bool,
    #[serde(rename = "typeSymbol", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_typeSymbol: WireText,
    #[serde(rename = "imports", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_imports: Vec<T_RemoteTypeImportModel>,
});
crate::wire_choices!(N_26_T_InvocationParameterModel_f_source, V0 => "json", V1 => "lookup");
crate::named_wire_record!(T_InvocationParameterModel {
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
    #[serde(rename = "wire", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_wire: WireText,
    #[serde(rename = "source", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_source: N_26_T_InvocationParameterModel_f_source,
    #[serde(rename = "lookup", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_lookup: MaybeMissing<WireText>,
    #[serde(rename = "optional", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_optional: MaybeMissing<True>,
    #[serde(rename = "boundary", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_boundary: T_RemoteBoundaryModel,
    #[serde(rename = "description", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_description: MaybeMissing<WireText>,
});
crate::wire_choices!(N_17_T_InvocationModel_f_mode, V0 => "stream");
crate::wire_choices!(N_43_N_35_N_17_T_InvocationModel_f_invocation_V0_f_kind, V0 => "direct");
crate::named_wire_record!(N_35_N_17_T_InvocationModel_f_invocation_V0 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_43_N_35_N_17_T_InvocationModel_f_invocation_V0_f_kind,
});
crate::wire_choices!(N_43_N_35_N_17_T_InvocationModel_f_invocation_V1_f_kind, V0 => "context");
crate::named_wire_record!(N_35_N_17_T_InvocationModel_f_invocation_V1 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_43_N_35_N_17_T_InvocationModel_f_invocation_V1_f_kind,
    #[serde(rename = "context", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_context: WireText,
    #[serde(rename = "wire", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_wire: WireText,
    #[serde(rename = "boundary", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_boundary: T_RemoteBoundaryModel,
});
crate::tagged_wire_union!(N_17_T_InvocationModel_f_invocation, "kind",
    V0(N_35_N_17_T_InvocationModel_f_invocation_V0) => ["direct"],
    V1(N_35_N_17_T_InvocationModel_f_invocation_V1) => ["context"],
);
impl N_17_T_InvocationModel_f_invocation {
    pub fn from_direct() -> Self { Self::V0(N_35_N_17_T_InvocationModel_f_invocation_V0 { f_kind: N_43_N_35_N_17_T_InvocationModel_f_invocation_V0_f_kind::V0 }) }
    pub fn from_context(f_context: WireText, f_wire: WireText, f_boundary: T_RemoteBoundaryModel) -> Self { Self::V1(N_35_N_17_T_InvocationModel_f_invocation_V1 { f_kind: N_43_N_35_N_17_T_InvocationModel_f_invocation_V1_f_kind::V0, f_context, f_wire, f_boundary }) }
}
crate::named_wire_record!(N_17_T_InvocationModel_f_scope {
    #[serde(rename = "context", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_context: WireText,
    #[serde(rename = "wire", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_wire: WireText,
});
crate::named_wire_record!(N_17_T_InvocationModel_f_uplink {
    #[serde(rename = "boundary", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_boundary: T_RemoteBoundaryModel,
});
crate::wire_choices!(N_37_N_17_T_InvocationModel_f_cancellation_f_parameter, V0 => "signal");
crate::named_wire_record!(N_17_T_InvocationModel_f_cancellation {
    #[serde(rename = "parameter", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_parameter: N_37_N_17_T_InvocationModel_f_cancellation_f_parameter,
});
crate::named_wire_record!(T_InvocationModel {
    #[serde(rename = "description", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_description: MaybeMissing<WireText>,
    #[serde(rename = "summary", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_summary: MaybeMissing<WireText>,
    #[serde(rename = "tags", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_tags: Vec<T_JsDocTagModel>,
    #[serde(rename = "jsDoc", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_jsDoc: MaybeMissing<WireText>,
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: WireText,
    #[serde(rename = "service", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_service: WireText,
    #[serde(rename = "namespace", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_namespace: WireText,
    #[serde(rename = "method", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_method: WireText,
    #[serde(rename = "implementation", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_implementation: MaybeMissing<WireText>,
    #[serde(rename = "mode", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_mode: MaybeMissing<N_17_T_InvocationModel_f_mode>,
    #[serde(rename = "invocation", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_invocation: N_17_T_InvocationModel_f_invocation,
    #[serde(rename = "scope", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_scope: MaybeMissing<N_17_T_InvocationModel_f_scope>,
    #[serde(rename = "parameters", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_parameters: Vec<T_InvocationParameterModel>,
    #[serde(rename = "uplink", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_uplink: MaybeMissing<N_17_T_InvocationModel_f_uplink>,
    #[serde(rename = "cancellation", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_cancellation: MaybeMissing<N_17_T_InvocationModel_f_cancellation>,
    #[serde(rename = "result", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_result: T_RemoteBoundaryModel,
    #[serde(rename = "location", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_location: T_SourceLocation,
});
crate::named_wire_record!(T_PackageModel {
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
    #[serde(rename = "root", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_root: WireText,
    #[serde(rename = "exports", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_exports: Vec<T_ExportModel>,
    #[serde(rename = "services", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_services: Vec<T_ServiceModel>,
    #[serde(rename = "events", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_events: Vec<T_EventModel>,
    #[serde(rename = "objects", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_objects: Vec<T_ObjectModel>,
    #[serde(rename = "schemas", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_schemas: Vec<T_SchemaModel>,
    #[serde(rename = "invocations", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_invocations: Vec<T_InvocationModel>,
});
crate::named_wire_record!(T_CrossFaceLink {
    #[serde(rename = "fromFace", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_fromFace: T_TypertFace,
    #[serde(rename = "fromPackage", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_fromPackage: WireText,
    #[serde(rename = "toFace", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_toFace: T_TypertFace,
    #[serde(rename = "toPackage", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_toPackage: WireText,
    #[serde(rename = "subpath", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_subpath: WireText,
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
});
crate::wire_choices!(N_20_T_TypeParameterModel_f_variance, V0 => "in", V1 => "out", V2 => "in-out");
crate::named_wire_record!(T_TypeParameterModel {
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: WireText,
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
    #[serde(rename = "const", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_const: bool,
    #[serde(rename = "constraint", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_constraint: MaybeMissing<T_TypeNodeId>,
    #[serde(rename = "default", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_default: MaybeMissing<T_TypeNodeId>,
    #[serde(rename = "variance", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_variance: MaybeMissing<N_20_T_TypeParameterModel_f_variance>,
});
crate::wire_choices!(T_MemberVisibility, V0 => "public", V1 => "protected", V2 => "private");
crate::wire_choices!(N_21_T_PropertyMemberModel_f_computed, V0 => "symbol", V1 => "dynamic");
crate::wire_choices!(N_21_T_PropertyMemberModel_f_kind, V0 => "property");
crate::named_wire_record!(T_PropertyMemberModel {
    #[serde(rename = "description", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_description: MaybeMissing<WireText>,
    #[serde(rename = "summary", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_summary: MaybeMissing<WireText>,
    #[serde(rename = "tags", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_tags: Vec<T_JsDocTagModel>,
    #[serde(rename = "jsDoc", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_jsDoc: MaybeMissing<WireText>,
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: WireText,
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
    #[serde(rename = "jsonName", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_jsonName: MaybeMissing<WireText>,
    #[serde(rename = "computed", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_computed: MaybeMissing<N_21_T_PropertyMemberModel_f_computed>,
    #[serde(rename = "optional", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_optional: bool,
    #[serde(rename = "readonly", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_readonly: bool,
    #[serde(rename = "async", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_async: bool,
    #[serde(rename = "abstract", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_abstract: bool,
    #[serde(rename = "static", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_static: bool,
    #[serde(rename = "visibility", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_visibility: T_MemberVisibility,
    #[serde(rename = "location", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_location: T_SourceLocation,
    #[serde(rename = "text", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_text: WireText,
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_21_T_PropertyMemberModel_f_kind,
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: T_TypeNodeId,
});
crate::wire_choices!(N_16_T_ParameterModel_f_binding, V0 => "identifier", V1 => "object", V2 => "array");
crate::named_wire_record!(T_ParameterModel {
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
    #[serde(rename = "binding", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_binding: N_16_T_ParameterModel_f_binding,
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: T_TypeNodeId,
    #[serde(rename = "optional", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_optional: bool,
    #[serde(rename = "rest", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_rest: bool,
    #[serde(rename = "receiver", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_receiver: bool,
    #[serde(rename = "initializer", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_initializer: MaybeMissing<WireText>,
});
crate::named_wire_record!(T_SignatureModel {
    #[serde(rename = "typeParameters", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_typeParameters: Vec<T_TypeParameterModel>,
    #[serde(rename = "parameters", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_parameters: Vec<T_ParameterModel>,
    #[serde(rename = "returns", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_returns: T_TypeNodeId,
});
crate::wire_choices!(N_19_T_MethodMemberModel_f_computed, V0 => "symbol", V1 => "dynamic");
crate::wire_choices!(N_19_T_MethodMemberModel_f_kind, V0 => "method");
crate::named_wire_record!(T_MethodMemberModel {
    #[serde(rename = "description", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_description: MaybeMissing<WireText>,
    #[serde(rename = "summary", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_summary: MaybeMissing<WireText>,
    #[serde(rename = "tags", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_tags: Vec<T_JsDocTagModel>,
    #[serde(rename = "jsDoc", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_jsDoc: MaybeMissing<WireText>,
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: WireText,
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
    #[serde(rename = "jsonName", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_jsonName: MaybeMissing<WireText>,
    #[serde(rename = "computed", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_computed: MaybeMissing<N_19_T_MethodMemberModel_f_computed>,
    #[serde(rename = "optional", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_optional: bool,
    #[serde(rename = "readonly", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_readonly: bool,
    #[serde(rename = "async", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_async: bool,
    #[serde(rename = "abstract", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_abstract: bool,
    #[serde(rename = "static", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_static: bool,
    #[serde(rename = "visibility", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_visibility: T_MemberVisibility,
    #[serde(rename = "location", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_location: T_SourceLocation,
    #[serde(rename = "text", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_text: WireText,
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_19_T_MethodMemberModel_f_kind,
    #[serde(rename = "signature", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_signature: T_SignatureModel,
});
crate::wire_choices!(N_21_T_AccessorMemberModel_f_computed, V0 => "symbol", V1 => "dynamic");
crate::wire_choices!(N_21_T_AccessorMemberModel_f_kind, V0 => "getter", V1 => "setter");
crate::named_wire_record!(T_AccessorMemberModel {
    #[serde(rename = "description", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_description: MaybeMissing<WireText>,
    #[serde(rename = "summary", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_summary: MaybeMissing<WireText>,
    #[serde(rename = "tags", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_tags: Vec<T_JsDocTagModel>,
    #[serde(rename = "jsDoc", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_jsDoc: MaybeMissing<WireText>,
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: WireText,
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
    #[serde(rename = "jsonName", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_jsonName: MaybeMissing<WireText>,
    #[serde(rename = "computed", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_computed: MaybeMissing<N_21_T_AccessorMemberModel_f_computed>,
    #[serde(rename = "optional", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_optional: bool,
    #[serde(rename = "readonly", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_readonly: bool,
    #[serde(rename = "async", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_async: bool,
    #[serde(rename = "abstract", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_abstract: bool,
    #[serde(rename = "static", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_static: bool,
    #[serde(rename = "visibility", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_visibility: T_MemberVisibility,
    #[serde(rename = "location", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_location: T_SourceLocation,
    #[serde(rename = "text", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_text: WireText,
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_21_T_AccessorMemberModel_f_kind,
    #[serde(rename = "signature", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_signature: T_SignatureModel,
});
crate::wire_choices!(N_22_T_SignatureMemberModel_f_computed, V0 => "symbol", V1 => "dynamic");
crate::wire_choices!(N_22_T_SignatureMemberModel_f_kind, V0 => "call", V1 => "construct", V2 => "index");
crate::named_wire_record!(T_SignatureMemberModel {
    #[serde(rename = "description", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_description: MaybeMissing<WireText>,
    #[serde(rename = "summary", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_summary: MaybeMissing<WireText>,
    #[serde(rename = "tags", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_tags: Vec<T_JsDocTagModel>,
    #[serde(rename = "jsDoc", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_jsDoc: MaybeMissing<WireText>,
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: WireText,
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
    #[serde(rename = "jsonName", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_jsonName: MaybeMissing<WireText>,
    #[serde(rename = "computed", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_computed: MaybeMissing<N_22_T_SignatureMemberModel_f_computed>,
    #[serde(rename = "optional", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_optional: bool,
    #[serde(rename = "readonly", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_readonly: bool,
    #[serde(rename = "async", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_async: bool,
    #[serde(rename = "abstract", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_abstract: bool,
    #[serde(rename = "static", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_static: bool,
    #[serde(rename = "visibility", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_visibility: T_MemberVisibility,
    #[serde(rename = "location", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_location: T_SourceLocation,
    #[serde(rename = "text", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_text: WireText,
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_22_T_SignatureMemberModel_f_kind,
    #[serde(rename = "signature", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_signature: T_SignatureModel,
});
crate::tagged_wire_union!(T_MemberModel, "kind",
    V0(T_PropertyMemberModel) => ["property"],
    V1(T_MethodMemberModel) => ["method"],
    V2(T_AccessorMemberModel) => ["getter", "setter"],
    V3(T_SignatureMemberModel) => ["call", "construct", "index"],
);
crate::named_wire_record!(T_TypeDeclarationPartModel {
    #[serde(rename = "description", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_description: MaybeMissing<WireText>,
    #[serde(rename = "summary", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_summary: MaybeMissing<WireText>,
    #[serde(rename = "tags", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_tags: Vec<T_JsDocTagModel>,
    #[serde(rename = "jsDoc", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_jsDoc: MaybeMissing<WireText>,
    #[serde(rename = "package", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_package: WireText,
    #[serde(rename = "location", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_location: T_SourceLocation,
    #[serde(rename = "typeParameters", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_typeParameters: Vec<T_TypeParameterModel>,
    #[serde(rename = "extends", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_extends: Vec<T_TypeNodeId>,
    #[serde(rename = "members", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_members: Vec<WireText>,
});
crate::named_wire_record!(T_EnumMemberModel {
    #[serde(rename = "description", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_description: MaybeMissing<WireText>,
    #[serde(rename = "summary", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_summary: MaybeMissing<WireText>,
    #[serde(rename = "tags", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_tags: Vec<T_JsDocTagModel>,
    #[serde(rename = "jsDoc", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_jsDoc: MaybeMissing<WireText>,
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
    #[serde(rename = "initializer", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_initializer: MaybeMissing<WireText>,
    #[serde(rename = "location", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_location: T_SourceLocation,
});
crate::wire_choices!(N_22_T_TypeDeclarationModel_f_kind, V0 => "interface", V1 => "class", V2 => "alias", V3 => "enum");
crate::named_wire_record!(T_TypeDeclarationModel {
    #[serde(rename = "description", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_description: MaybeMissing<WireText>,
    #[serde(rename = "summary", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_summary: MaybeMissing<WireText>,
    #[serde(rename = "tags", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_tags: Vec<T_JsDocTagModel>,
    #[serde(rename = "jsDoc", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_jsDoc: MaybeMissing<WireText>,
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: T_SymbolId,
    #[serde(rename = "package", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_package: WireText,
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_22_T_TypeDeclarationModel_f_kind,
    #[serde(rename = "abstract", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_abstract: bool,
    #[serde(rename = "exported", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_exported: bool,
    #[serde(rename = "location", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_location: T_SourceLocation,
    #[serde(rename = "text", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_text: WireText,
    #[serde(rename = "typeParameters", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_typeParameters: Vec<T_TypeParameterModel>,
    #[serde(rename = "extends", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_extends: Vec<T_TypeNodeId>,
    #[serde(rename = "implements", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_implements: Vec<T_TypeNodeId>,
    #[serde(rename = "members", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_members: Vec<T_MemberModel>,
    #[serde(rename = "parts", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_parts: MaybeMissing<Vec<T_TypeDeclarationPartModel>>,
    #[serde(rename = "type", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_type: MaybeMissing<T_TypeNodeId>,
    #[serde(rename = "enumMembers", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_enumMembers: MaybeMissing<Vec<T_EnumMemberModel>>,
});
crate::wire_choices!(N_24_T_SourceDeclarationModel_f_kind, V0 => "interface", V1 => "class", V2 => "alias", V3 => "enum");
crate::named_wire_record!(T_SourceDeclarationModel {
    #[serde(rename = "face", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_face: T_TypertFace,
    #[serde(rename = "package", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_package: WireText,
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_24_T_SourceDeclarationModel_f_kind,
    #[serde(rename = "location", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_location: T_SourceLocation,
    #[serde(rename = "text", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_text: WireText,
});
crate::wire_choices!(N_12_T_MemberBase_f_computed, V0 => "symbol", V1 => "dynamic");
crate::named_wire_record!(T_MemberBase {
    #[serde(rename = "description", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_description: MaybeMissing<WireText>,
    #[serde(rename = "summary", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_summary: MaybeMissing<WireText>,
    #[serde(rename = "tags", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_tags: Vec<T_JsDocTagModel>,
    #[serde(rename = "jsDoc", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_jsDoc: MaybeMissing<WireText>,
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: WireText,
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
    #[serde(rename = "jsonName", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_jsonName: MaybeMissing<WireText>,
    #[serde(rename = "computed", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_computed: MaybeMissing<N_12_T_MemberBase_f_computed>,
    #[serde(rename = "optional", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_optional: bool,
    #[serde(rename = "readonly", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_readonly: bool,
    #[serde(rename = "async", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_async: bool,
    #[serde(rename = "abstract", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_abstract: bool,
    #[serde(rename = "static", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_static: bool,
    #[serde(rename = "visibility", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_visibility: T_MemberVisibility,
    #[serde(rename = "location", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_location: T_SourceLocation,
    #[serde(rename = "text", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_text: WireText,
});
crate::wire_choices!(N_25_N_17_T_TypeTargetModel_V0_f_kind, V0 => "declaration");
crate::named_wire_record!(N_17_T_TypeTargetModel_V0 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_25_N_17_T_TypeTargetModel_V0_f_kind,
    #[serde(rename = "symbol", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_symbol: T_SymbolId,
});
crate::wire_choices!(N_25_N_17_T_TypeTargetModel_V1_f_kind, V0 => "type-parameter");
crate::named_wire_record!(N_17_T_TypeTargetModel_V1 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_25_N_17_T_TypeTargetModel_V1_f_kind,
    #[serde(rename = "parameter", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_parameter: WireText,
});
crate::wire_choices!(N_25_N_17_T_TypeTargetModel_V2_f_kind, V0 => "cross-face");
crate::named_wire_record!(N_17_T_TypeTargetModel_V2 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_25_N_17_T_TypeTargetModel_V2_f_kind,
    #[serde(rename = "face", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_face: T_TypertFace,
    #[serde(rename = "package", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_package: WireText,
    #[serde(rename = "subpath", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_subpath: WireText,
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
});
crate::wire_choices!(N_25_N_17_T_TypeTargetModel_V3_f_kind, V0 => "external");
crate::named_wire_record!(N_17_T_TypeTargetModel_V3 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_25_N_17_T_TypeTargetModel_V3_f_kind,
    #[serde(rename = "module", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_module: WireText,
    #[serde(rename = "subpath", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_subpath: WireText,
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
});
crate::wire_choices!(N_25_N_17_T_TypeTargetModel_V4_f_kind, V0 => "standard");
crate::named_wire_record!(N_17_T_TypeTargetModel_V4 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_25_N_17_T_TypeTargetModel_V4_f_kind,
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
});
crate::tagged_wire_union!(T_TypeTargetModel, "kind",
    V0(N_17_T_TypeTargetModel_V0) => ["declaration"],
    V1(N_17_T_TypeTargetModel_V1) => ["type-parameter"],
    V2(N_17_T_TypeTargetModel_V2) => ["cross-face"],
    V3(N_17_T_TypeTargetModel_V3) => ["external"],
    V4(N_17_T_TypeTargetModel_V4) => ["standard"],
);
impl T_TypeTargetModel {
    pub fn from_declaration(f_symbol: T_SymbolId) -> Self { Self::V0(N_17_T_TypeTargetModel_V0 { f_kind: N_25_N_17_T_TypeTargetModel_V0_f_kind::V0, f_symbol }) }
    pub fn from_external(f_module: WireText, f_subpath: WireText, f_name: WireText) -> Self { Self::V3(N_17_T_TypeTargetModel_V3 { f_kind: N_25_N_17_T_TypeTargetModel_V3_f_kind::V0, f_module, f_subpath, f_name }) }
    pub fn from_standard(f_name: WireText) -> Self { Self::V4(N_17_T_TypeTargetModel_V4 { f_kind: N_25_N_17_T_TypeTargetModel_V4_f_kind::V0, f_name }) }
}
crate::named_wire_record!(T_TupleElementModel {
    #[serde(rename = "name", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_name: MaybeMissing<WireText>,
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: T_TypeNodeId,
    #[serde(rename = "optional", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_optional: bool,
    #[serde(rename = "rest", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_rest: bool,
});
crate::named_wire_record!(T_TemplateSpanModel {
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: T_TypeNodeId,
    #[serde(rename = "text", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_text: WireText,
});

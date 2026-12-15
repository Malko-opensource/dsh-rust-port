//! Source bindings mapped to their existing native definitions.
#![allow(non_snake_case, unused_imports)]
pub use crate::scalar_declarations::port_contracts_1ec37cc93711::C_RUN_CODE_NAME as C_RUN_CODE_NAME;
pub use crate::error_classes::port_contracts_1ec37cc93711::C_ToolCompositionError as C_ToolCompositionError;
pub use crate::error_classes::port_contracts_1ec37cc93711::ToolCompositionError as f_ToolCompositionError;
pub use crate::scalar_declarations::port_contracts_1ec37cc93711::C_TOOL_ABORTED as C_TOOL_ABORTED;
pub use crate::scalar_declarations::port_contracts_1ec37cc93711::C_TOOL_ABORTED_BEFORE_DISPATCH as C_TOOL_ABORTED_BEFORE_DISPATCH;
pub use crate::error_classes::port_registry_de2a7d1e7e36::C_ToolRegistryUnavailableError as C_ToolRegistryUnavailableError;
pub use crate::error_classes::port_registry_de2a7d1e7e36::ToolRegistryUnavailableError as f_ToolRegistryUnavailableError;
pub use crate::error_classes::port_contracts_1ec37cc93711::T_ToolCompositionError as T_ToolCompositionError;
pub use crate::wire_records::port_contracts_1ec37cc93711::T_ToolExecutionMode as T_ToolExecutionMode;
pub use crate::wire_records::port_contracts_1ec37cc93711::T_ToolErrorInfo as T_ToolErrorInfo;
pub use crate::wire_records::port_contracts_1ec37cc93711::T_ToolFailure as T_ToolFailure;
pub use crate::public_types::port_contracts_1ec37cc93711::T_PreToolDecision as T_PreToolDecision;
pub use crate::wire_records::port_contracts_1ec37cc93711::T_ToolRestriction as T_ToolRestriction;
pub use crate::wire_records::port_contracts_1ec37cc93711::T_ToolGuardDenial as T_ToolGuardDenial;
pub use crate::error_classes::port_registry_de2a7d1e7e36::T_ToolRegistryUnavailableError as T_ToolRegistryUnavailableError;
pub use crate::wire_records::port_schema_b7778805b0bf::T_ValueSchemaAnnotations as T_ValueSchemaAnnotations;
pub use crate::wire_records::port_schema_b7778805b0bf::T_StringValueSchemaSpec as T_StringValueSchemaSpec;
pub use crate::wire_records::port_schema_b7778805b0bf::T_NumberValueSchemaSpec as T_NumberValueSchemaSpec;
pub use crate::wire_records::port_schema_b7778805b0bf::T_IntegerValueSchemaSpec as T_IntegerValueSchemaSpec;
pub use crate::wire_records::port_schema_b7778805b0bf::T_BooleanValueSchemaSpec as T_BooleanValueSchemaSpec;
pub use crate::wire_records::port_schema_b7778805b0bf::T_NullValueSchemaSpec as T_NullValueSchemaSpec;
pub use crate::wire_records::port_schema_b7778805b0bf::T_JsonValueSchemaSpec as T_JsonValueSchemaSpec;
pub use crate::wire_records::port_json_schema_826b97b88ad2::T_JsonSchemaScalar as T_JsonSchemaScalar;
pub use crate::contracts::port_json_schema_826b97b88ad2::T_JsonSchemaType as T_JsonSchemaType;
pub use crate::contracts::port_presentation_7a79d814faa9::T_ToolCallKind as T_ToolCallKind;
pub use crate::wire_records::port_presentation_7a79d814faa9::T_FileLocation as T_FileLocation;
pub use crate::wire_records::port_presentation_7a79d814faa9::T_FileDiff as T_FileDiff;
pub use crate::wire_records::port_presentation_7a79d814faa9::T_TerminalCallView as T_TerminalCallView;
pub use crate::wire_records::port_presentation_7a79d814faa9::T_DiffCallView as T_DiffCallView;
pub use crate::wire_records::port_presentation_7a79d814faa9::T_ReadFileLine as T_ReadFileLine;
pub use crate::wire_records::port_presentation_7a79d814faa9::T_TerminalResultView as T_TerminalResultView;
pub use crate::wire_records::port_presentation_7a79d814faa9::T_DiffResultView as T_DiffResultView;
pub use crate::wire_records::port_presentation_7a79d814faa9::T_SearchLineMatch as T_SearchLineMatch;
pub use crate::wire_records::port_presentation_7a79d814faa9::T_SearchFileMatches as T_SearchFileMatches;
pub use crate::wire_records::port_presentation_7a79d814faa9::T_SearchMatchesResultView as T_SearchMatchesResultView;
pub use crate::wire_records::port_presentation_7a79d814faa9::T_SearchPathsResultView as T_SearchPathsResultView;
pub use crate::wire_records::port_presentation_7a79d814faa9::T_SearchResultView as T_SearchResultView;
pub use crate::wire_records::port_presentation_7a79d814faa9::T_WebSource as T_WebSource;
pub use crate::wire_records::port_presentation_7a79d814faa9::T_WebResultView as T_WebResultView;
pub use crate::wire_records::port_presentation_7a79d814faa9::T_WebSearchResultView as T_WebSearchResultView;
pub use crate::wire_records::port_presentation_7a79d814faa9::T_WebFetchResultView as T_WebFetchResultView;
pub(crate) mod imports {
    pub use crate::error_classes::port_registry_de2a7d1e7e36::C_ToolRegistryUnavailableError as C_ToolRegistryUnavailableError;
    pub use crate::error_classes::port_registry_de2a7d1e7e36::ToolRegistryUnavailableError as f_ToolRegistryUnavailableError;
    pub use crate::scalar_declarations::port_contracts_1ec37cc93711::C_RUN_CODE_NAME as C_RUN_CODE_NAME;
    pub use crate::error_classes::port_contracts_1ec37cc93711::C_ToolCompositionError as C_ToolCompositionError;
    pub use crate::error_classes::port_contracts_1ec37cc93711::ToolCompositionError as f_ToolCompositionError;
}
pub(crate) fn f_inclusionCycle() -> crate::error_classes::NativeError {
    imports::f_ToolCompositionError(&crate::wire::WireText(vec![116, 111, 111, 108, 32, 114, 101, 103, 105, 115, 116, 114, 121, 32, 105, 110, 99, 108, 117, 115, 105, 111, 110, 32, 99, 121, 99, 108, 101, 32, 114, 101, 97, 99, 104, 101, 115, 32, 99, 116, 120, 46, 116, 111, 111, 108, 115]))
}

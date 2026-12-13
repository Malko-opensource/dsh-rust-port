#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_imports)]
use super::{ClassInstance, ClassTag, NativeCause, NativeError, NativeErrorConstructor, WireText, join_text};
pub static C_MissingTemplateValue: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/mcp/mcp-client/src/templates.ts", "MissingTemplateValue", &super::port_diagnostic_d283862a6d47::C_McpLocalError,
    |args, _cause| (args.len() == 1).then(|| MissingTemplateValue(&args[0])),
);
pub enum Tag_MissingTemplateValue {}
impl ClassTag for Tag_MissingTemplateValue { fn constructor() -> &'static NativeErrorConstructor { &C_MissingTemplateValue } }
pub type T_MissingTemplateValue<'a> = ClassInstance<'a, Tag_MissingTemplateValue>;
pub fn MissingTemplateValue(p0: &WireText) -> NativeError {
    NativeError::registered(
        &C_MissingTemplateValue, true,
        p0.clone(), None,
        [
            ("code", Some(WireText::from("MCP_CREDENTIAL_NOT_FOUND"))),
            ("name", Some(WireText::from("McpLocalError"))),
        ],
    )
}

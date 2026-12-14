//! Source bindings mapped to their existing native definitions.
#![allow(non_snake_case, unused_imports)]
pub fn f_isNativeConfigSchema(value: &crate::native_property_values::PropertyValue) -> Result<bool, crate::native_callback_exception::CallbackException> {
    let Some(get) = value.getter() else { return Ok(false); };
    let field1 = get(crate::native_property_values::PropertyKey::Text(&[109,101,116,97]))?;
    Ok(((((get(crate::native_property_values::PropertyKey::RegisteredSymbol(&[115,99,104,101,109,97,115,116,101,114,121]))?).is_boolean(true) && (get(crate::native_property_values::PropertyKey::Text(&[116,121,112,101]))?).js_typeof() == "string") && !(field1).is_null()) && (field1).js_typeof() == "object"))
}
pub fn narrowed_isNativeConfigSchema(value: &crate::native_property_values::PropertyValue) -> Result<Option<crate::native_property_values::Guarded<'_, crate::public_types::port_types_2fed42d94585::T_NativeConfigSchema>>, crate::native_callback_exception::CallbackException> {
    crate::native_property_values::Guarded::check(value, f_isNativeConfigSchema)
}

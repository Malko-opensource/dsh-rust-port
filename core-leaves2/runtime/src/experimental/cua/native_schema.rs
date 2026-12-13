//! `src/native-schema.ts`: the native admission tables derived from the
//! shared operation schemas. For every request and native-only operation,
//! `fields` lists the parameter names a native helper admits (relative
//! coordinate variants removed, `relative` dropped, Host resource fields
//! added) and `enums` the string values of enum-typed fields (array items
//! included). Platform fields and private operations are accepted. The
//! generated JSON Schema text (`json`, `z.toJSONSchema` output consumed by the
//! Windows generator) is not reproduced.

use indexmap::{IndexMap, IndexSet};
use serde_json::Value;

use super::protocol::{native_only_operations, native_resource_parameters, request};
use super::schema::Schema;

/// Admission tables by method name, in declaration order.
#[derive(Debug, Default, PartialEq)]
pub struct NativeProtocol {
    pub fields: IndexMap<String, IndexSet<String>>,
    pub enums: IndexMap<String, IndexMap<String, IndexSet<String>>>,
}

fn unwrap(schema: &Schema) -> &Schema {
    match schema {
        Schema::Optional(inner)
        | Schema::Default(inner, _)
        | Schema::Refine(inner, _)
        | Schema::SuperRefine(inner, _) => unwrap(inner),
        other => other,
    }
}

/// String enum values of a property, as `toJSONSchema` emits `enum` (arrays use their items).
fn enum_values(schema: &Schema) -> Option<Vec<&'static str>> {
    match unwrap(schema) {
        Schema::Array(item) => match unwrap(item) {
            Schema::Enum(values) => Some(values.clone()),
            _ => None,
        },
        Schema::Enum(values) => Some(values.clone()),
        _ => None,
    }
}

fn is_relative_variant(shape: &[(&'static str, Schema)]) -> bool {
    shape.iter().any(|(name, schema)| {
        *name == "relative"
            && matches!(schema, Schema::Literal(values) if values == &[Value::Bool(true)])
    })
}

/// `nativeProtocol()` with no platform fields or private operations.
pub fn native_protocol() -> NativeProtocol {
    native_protocol_with(&[], &[])
}

/// `nativeProtocol(platformFields, privateOperations)`: a platform entry replaces the
/// Host resource fields of its method, and private operations follow the shared ones.
pub fn native_protocol_with(
    platform_fields: &[(&str, Vec<(&'static str, Schema)>)],
    private_operations: &[Schema],
) -> NativeProtocol {
    let Schema::Discriminated { options, .. } = request() else {
        unreachable!("Request is a discriminated union")
    };
    let mut out = NativeProtocol::default();
    let native_only = native_only_operations();
    for operation in options
        .iter()
        .chain(native_only.iter())
        .chain(private_operations)
    {
        let shape = operation.shape().expect("operation object");
        // `shape.method` and `shape.params`, by name rather than declaration order.
        let field = |key: &str| {
            shape
                .iter()
                .find(|(name, _)| *name == key)
                .map(|(_, schema)| schema)
                .unwrap_or_else(|| panic!("native operation without {key}"))
        };
        let method = match field("method") {
            Schema::Literal(values) => values[0].as_str().expect("string method").to_owned(),
            _ => unreachable!("method literal"),
        };
        let variants: Vec<&[(&'static str, Schema)]> = match field("params") {
            Schema::Union(options) => options
                .iter()
                .filter_map(Schema::shape)
                .filter(|variant| !is_relative_variant(variant))
                .collect(),
            params => vec![params.shape().expect("object params")],
        };
        let extension = platform_fields
            .iter()
            .find(|(name, _)| *name == method)
            .map(|(_, fields)| fields.clone())
            .or_else(|| native_resource_parameters(&method))
            .unwrap_or_default();
        let mut names = IndexSet::new();
        let mut values: IndexMap<String, IndexSet<String>> = IndexMap::new();
        for variant in variants {
            // `{ ...variant.properties, ...extra.properties }`: a Host field keeps the
            // variant's position but its own schema.
            let properties = variant
                .iter()
                .filter(|(name, _)| *name != "relative")
                .map(|(name, own)| {
                    extension
                        .iter()
                        .find(|(host, _)| host == name)
                        .map_or((name, own), |(host, schema)| (host, schema))
                })
                .chain(
                    extension
                        .iter()
                        .filter(|(name, _)| !variant.iter().any(|(own, _)| own == name))
                        .map(|(name, schema)| (name, schema)),
                );
            for (name, schema) in properties {
                names.insert((*name).to_owned());
                if let Some(allowed) = enum_values(schema) {
                    let set = values.entry((*name).to_owned()).or_default();
                    set.extend(allowed.iter().map(|v| (*v).to_owned()));
                }
            }
        }
        if !values.is_empty() {
            out.enums.insert(method.clone(), values);
        }
        out.fields.insert(method, names);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    // Recorded from `nativeProtocol()` of the original in the checks copy
    // (tests/native-schema.spec.ts covers invoke, pressKey, sendKeyEvent and toggleMouse).
    #[test]
    fn matches_the_recorded_admission_tables() {
        let expected: Value =
            serde_json::from_str(include_str!("native_schema_expected.json")).unwrap();
        let native = native_protocol();
        let mut actual = serde_json::Map::new();
        for (method, fields) in &native.fields {
            let enums: serde_json::Map<String, Value> = native
                .enums
                .get(method)
                .map(|e| {
                    e.iter()
                        .map(|(k, v)| {
                            (
                                k.clone(),
                                Value::from(v.iter().cloned().collect::<Vec<_>>()),
                            )
                        })
                        .collect()
                })
                .unwrap_or_default();
            actual.insert(
                method.clone(),
                serde_json::json!({"fields": fields.iter().cloned().collect::<Vec<_>>(), "enums": enums}),
            );
        }
        assert_eq!(Value::Object(actual), expected);
        assert_eq!(
            native.fields["invoke"].iter().collect::<Vec<_>>(),
            ["appHandle", "windowId", "snapshotId", "elementId"]
        );
        assert!(!native
            .enums
            .get("pressKey")
            .is_some_and(|e| e.contains_key("modifiers")));

        // Platform fields replace a method's Host fields; private operations are admitted.
        use super::super::schema::z;
        let private = z::object(vec![
            ("method", z::literal(Value::from("windowsOnly"))),
            (
                "params",
                z::object(vec![("mode", z::enumeration(&["a", "b"]))]),
            ),
        ]);
        let platform = native_protocol_with(
            &[("paste", vec![("format", z::enumeration(&["text", "html"]))])],
            &[private],
        );
        assert_eq!(
            platform.fields["windowsOnly"].iter().collect::<Vec<_>>(),
            ["mode"]
        );
        assert!(platform.fields["paste"].contains("format"));
        assert!(!platform.fields["paste"].contains("maxClipboardBytes"));
        assert_eq!(platform.enums["windowsOnly"]["mode"].len(), 2);

        // Properties are found by name: `params` may be declared before `method`.
        let reordered = z::object(vec![
            ("params", z::object(vec![("flag", z::boolean())])),
            ("method", z::literal(Value::from("paramsFirst"))),
        ]);
        let platform = native_protocol_with(&[], &[reordered]);
        assert_eq!(
            platform.fields["paramsFirst"].iter().collect::<Vec<_>>(),
            ["flag"]
        );
    }
}

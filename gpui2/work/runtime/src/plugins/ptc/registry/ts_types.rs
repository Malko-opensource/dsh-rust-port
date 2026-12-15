//! TypeScript SDK declarations for PTC programs (`ts-types.ts`):
//! `jsonSchemaToTs` over the supported JSON-schema subset (total: anything
//! unsupported renders `unknown`) and the `renderToolsSdk` prompt section.
use crate::plugins::ptc::seam::PtcProgramFormat;
use serde_json::{Map, Value};

/// One binding's model-facing schema plus its output schema (`ToolSdkSchema`).
#[derive(Clone, Debug, PartialEq)]
pub struct ToolSdkSchema {
    pub name: String,
    pub description: String,
    pub parameters: Value,
    pub output: Value,
}

fn identifier(name: &str) -> bool {
    let mut chars = name.chars();
    chars.next().is_some_and(|c| c.is_ascii_alphabetic() || c == '_' || c == '$')
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '$')
}

fn render_key(name: &str) -> String {
    if identifier(name) { name.to_owned() } else { serde_json::to_string(name).expect("key") }
}

fn pad(indent: usize) -> String {
    "  ".repeat(indent)
}

/// JS `\s` (ECMAScript WhiteSpace and LineTerminator).
fn js_space(c: char) -> bool {
    matches!(c, '\t' | '\n' | '\u{b}' | '\u{c}' | '\r' | ' ' | '\u{a0}' | '\u{1680}' | '\u{2028}' | '\u{2029}' | '\u{202f}' | '\u{205f}' | '\u{3000}' | '\u{feff}')
        || ('\u{2000}'..='\u{200a}').contains(&c)
}

fn doc_lines(description: Option<&Value>, indent: usize) -> Vec<String> {
    let Some(description) = description.and_then(Value::as_str).filter(|d| !d.is_empty()) else { return Vec::new() };
    let mut collapsed = String::new();
    let mut in_space = false;
    for c in description.chars() {
        if js_space(c) {
            if !in_space {
                collapsed.push(' ');
            }
            in_space = true;
        } else {
            collapsed.push(c);
            in_space = false;
        }
    }
    let trimmed = collapsed.trim_matches(js_space);
    vec![format!("{}/** {} */", pad(indent), trimmed.replace("*/", r"*\/"))]
}

const CONSTRAINT_KEYWORDS: [&str; 7] = ["type", "oneOf", "properties", "required", "additionalProperties", "items", "enum"];
const ANNOTATION_KEYWORDS: [&str; 4] = ["description", "title", "default", "examples"];
const SIBLINGS: [&str; 6] = ["properties", "required", "additionalProperties", "items", "enum", "const"];

fn scalar_matches(kind: &str, value: &Value) -> bool {
    match kind {
        "string" => value.is_string(),
        "number" => value.is_number(),
        "integer" => value.as_f64().is_some_and(|n| n.fract() == 0.0),
        "boolean" => value.is_boolean(),
        "null" => value.is_null(),
        _ => false,
    }
}

/// `assertSupportedJsonSchema(schema)` as a verdict (`checkSchemaNode`
/// without violation texts, iterative like the original).
pub(crate) fn supported(schema: &Value) -> bool {
    let mut stack: Vec<&Value> = vec![schema];
    while let Some(node) = stack.pop() {
        let Some(map) = node.as_object() else { return false };
        for key in map.keys() {
            if !CONSTRAINT_KEYWORDS.contains(&key.as_str()) && key != "const" && !ANNOTATION_KEYWORDS.contains(&key.as_str()) {
                return false;
            }
        }
        if map.get("description").is_some_and(|d| !d.is_string()) || map.get("title").is_some_and(|t| !t.is_string()) {
            return false;
        }
        let (has_type, has_one_of) = (map.contains_key("type"), map.contains_key("oneOf"));
        if has_type && has_one_of {
            return false;
        }
        if !has_type && !has_one_of {
            if SIBLINGS.iter().any(|key| map.contains_key(*key)) {
                return false;
            }
            continue;
        }
        if has_one_of {
            if SIBLINGS.iter().any(|key| map.contains_key(*key)) {
                return false;
            }
            match map["oneOf"].as_array() {
                Some(options) if options.len() >= 2 => stack.extend(options.iter()),
                _ => return false,
            }
            continue;
        }
        let Some(kind) = map["type"].as_str().filter(|t| ["object", "array", "string", "number", "integer", "boolean", "null"].contains(t)) else {
            return false;
        };
        let scalar = !["object", "array"].contains(&kind);
        for (key, ok) in [
            ("properties", kind == "object"),
            ("required", kind == "object"),
            ("additionalProperties", kind == "object"),
            ("items", kind == "array"),
            ("enum", scalar),
            ("const", scalar),
        ] {
            if map.contains_key(key) && !ok {
                return false;
            }
        }
        match kind {
            "object" => {
                let properties = map.get("properties");
                if let Some(properties) = properties {
                    let Some(properties) = properties.as_object() else { return false };
                    stack.extend(properties.values());
                }
                if let Some(required) = map.get("required") {
                    let Some(required) = required.as_array() else { return false };
                    for entry in required {
                        let Some(key) = entry.as_str() else { return false };
                        if !properties.and_then(Value::as_object).is_some_and(|p| p.contains_key(key)) {
                            return false;
                        }
                    }
                }
                if map.get("additionalProperties").is_some_and(|a| !a.is_boolean()) {
                    return false;
                }
            }
            "array" => {
                if let Some(items) = map.get("items") {
                    stack.push(items);
                }
            }
            _ => {
                let allowed = map.get("enum");
                let enum_valid = allowed
                    .and_then(Value::as_array)
                    .is_some_and(|values| !values.is_empty() && values.iter().all(|v| scalar_matches(kind, v)));
                if allowed.is_some() && !enum_valid {
                    return false;
                }
                if let Some(constant) = map.get("const") {
                    if !scalar_matches(kind, constant) || (enum_valid && !allowed.and_then(Value::as_array).is_some_and(|values| values.contains(constant))) {
                        return false;
                    }
                }
            }
        }
    }
    true
}

/// A rendered type and whether it contains a union or intersection.
struct Doc {
    text: String,
    compound: bool,
}

fn doc(text: String) -> Doc {
    let compound = text.contains('|') || text.contains('&');
    Doc { text, compound }
}

fn scalar(node: &Map<String, Value>, kind: &str) -> String {
    let broad = if kind == "integer" { "number" } else { kind };
    if let Some(constant) = node.get("const") {
        return serde_json::to_string(constant).expect("const");
    }
    if let Some(values) = node.get("enum").and_then(Value::as_array) {
        return values.iter().map(|v| serde_json::to_string(v).expect("enum")).collect::<Vec<_>>().join(" | ");
    }
    broad.to_owned()
}

enum Task<'a> {
    Visit(&'a Value, usize),
    OneOf(usize),
    Array,
    Object(&'a Map<String, Value>, usize, Vec<String>),
}

fn render_supported(schema: &Value, indent: usize) -> String {
    // Iterative post-order rendering (deep unions must not use the call stack).
    let mut tasks: Vec<Task> = vec![Task::Visit(schema, indent)];
    let mut done: Vec<Doc> = Vec::new();
    while let Some(task) = tasks.pop() {
        match task {
            Task::Visit(node, indent) => {
                let map = node.as_object().expect("supported node");
                if let Some(options) = map.get("oneOf").and_then(Value::as_array) {
                    tasks.push(Task::OneOf(options.len()));
                    for option in options.iter().rev() {
                        tasks.push(Task::Visit(option, indent));
                    }
                    continue;
                }
                let Some(kind) = map.get("type").and_then(Value::as_str) else {
                    done.push(doc("JsonValue".into()));
                    continue;
                };
                match kind {
                    "string" | "number" | "integer" | "boolean" | "null" => done.push(doc(scalar(map, kind))),
                    "array" => match map.get("items") {
                        None => done.push(doc("JsonValue[]".into())),
                        Some(items) => {
                            tasks.push(Task::Array);
                            tasks.push(Task::Visit(items, indent));
                        }
                    },
                    "object" => {
                        let open = map.get("additionalProperties") != Some(&Value::Bool(false));
                        let properties = map.get("properties").and_then(Value::as_object).filter(|p| !p.is_empty());
                        if let Some(properties) = properties {
                            let required: Vec<String> = map
                                .get("required")
                                .and_then(Value::as_array)
                                .map(|r| r.iter().filter_map(Value::as_str).map(str::to_owned).collect())
                                .unwrap_or_default();
                            tasks.push(Task::Object(map, indent, required));
                            for (_, child) in properties.iter().rev() {
                                tasks.push(Task::Visit(child, indent + 1));
                            }
                        } else {
                            done.push(doc(if open { "Record<string, JsonValue>" } else { "Record<string, never>" }.into()));
                        }
                    }
                    _ => done.push(doc("unknown".into())),
                }
            }
            Task::OneOf(count) => {
                let parts = done.split_off(done.len() - count);
                let compound = count > 1 || parts.iter().any(|p| p.compound);
                let text = parts.into_iter().map(|p| p.text).collect::<Vec<_>>().join(" | ");
                done.push(Doc { text, compound });
            }
            Task::Array => {
                let child = done.pop().expect("item");
                done.push(if child.compound {
                    Doc { text: format!("({})[]", child.text), compound: true }
                } else {
                    Doc { text: format!("{}[]", child.text), compound: false }
                });
            }
            Task::Object(map, indent, required) => {
                let properties = map["properties"].as_object().expect("properties");
                let children = done.split_off(done.len() - properties.len());
                let mut text = String::from("{");
                let mut compound = false;
                for ((name, property), child) in properties.iter().zip(children) {
                    for line in doc_lines(property.get("description"), indent + 1) {
                        text.push('\n');
                        text.push_str(&line);
                    }
                    let optional = if required.contains(name) { "" } else { "?" };
                    text.push_str(&format!("\n{}{}{optional}: {};", pad(indent + 1), render_key(name), child.text));
                    compound |= child.compound;
                }
                text.push_str(&format!("\n{}}}", pad(indent)));
                if map.get("additionalProperties") == Some(&Value::Bool(false)) {
                    done.push(Doc { compound: compound || text.contains('|') || text.contains('&'), text });
                } else {
                    done.push(Doc { text: format!("{text} & Record<string, JsonValue>"), compound: true });
                }
            }
        }
    }
    done.pop().map_or_else(|| "unknown".into(), |d| d.text)
}

/// `jsonSchemaToTs(schema, indent)`.
pub fn json_schema_to_ts(schema: &Value, indent: usize) -> String {
    if !schema.is_object() || !supported(schema) {
        return "unknown".into();
    }
    render_supported(schema, indent)
}

fn sdk_instructions(format: PtcProgramFormat) -> String {
    let description = if format == PtcProgramFormat::FunctionBody {
        "the body of an async TypeScript function (erasable syntax only — no `enum` or namespaces; type annotations are advisory, the code runs type-stripped)"
    } else {
        "the program to execute"
    };
    format!("## Writing code for run_code\n\n`run_code` takes two required arguments: `code`, {description}, and `description`, a short summary of what the program does. The declarations below are SDK bindings for this program. A declaration does not make its name a directly callable tool; only names supplied as separate tool schemas may be called directly.")
}

const PROGRAM_INSTRUCTIONS: &str = "Inside the program:

- Call tools as `await tools.name(args)` — quoted access for exotic names: `tools[\"my-tool\"](args)`. Every call resolves to its declared value, which may be an Image. Tool arguments must be lossless JSON.
- A FAILED tool call rejects with `ToolCallError`, whose `toolName` identifies the failed tool and whose `message` is human-readable — `try/catch` it to handle and continue.
- Independent read-only calls MAY overlap under `Promise.all` (safe calls run concurrently; mutating calls run alone, in submission order). Sequence dependent work with `await`.
- Show selected values and images with `inspect(...values)`; every other intermediate result stays out of the conversation, so extract just what you need.
- Inspecting a tool result directly shows the text that tool call returns; for example, `inspect(await tools.read({ file_path: 'README.md' }))` prints its line-numbered content.

Program-only SDK bindings:";

fn accepts_example(schema: Option<&Value>, value: &str) -> bool {
    let Some(schema) = schema else { return false };
    schema.get("type").and_then(Value::as_str) == Some("string")
        && schema.get("const").is_none_or(|c| c == value)
        && schema.get("enum").is_none_or(|e| e.as_array().is_some_and(|values| values.iter().any(|v| v == value)))
}

fn bash_example(schemas: &[&ToolSdkSchema]) -> String {
    let Some(bash) = schemas.iter().find(|schema| schema.name == "bash") else { return String::new() };
    let parameters = &bash.parameters;
    if parameters.get("type").and_then(Value::as_str) != Some("object") {
        return String::new();
    }
    let required: Vec<&str> = parameters.get("required").and_then(Value::as_array).map(|r| r.iter().filter_map(Value::as_str).collect()).unwrap_or_default();
    if required.iter().any(|name| *name != "command" && *name != "description") {
        return String::new();
    }
    let properties = parameters.get("properties");
    if !accepts_example(properties.and_then(|p| p.get("command")), "pwd") {
        return String::new();
    }
    let needs_description = required.contains(&"description");
    if needs_description && !accepts_example(properties.and_then(|p| p.get("description")), "Show current directory") {
        return String::new();
    }
    let description = if needs_description { "description: 'Show current directory', " } else { "" };
    let program = format!("inspect(await tools.bash({{ {description}command: 'pwd' }}))");
    format!(" When no separate `bash` schema is supplied, invoke a declared `bash` binding inside `run_code`:\n\n`run_code({{ code: \"{program}\", description: \"Show current directory\" }})`")
}

/// `renderToolsSdk(schemas, programFormat)`.
pub fn render_tools_sdk(schemas: &[ToolSdkSchema], format: PtcProgramFormat) -> String {
    let mut sorted: Vec<&ToolSdkSchema> = schemas.iter().collect();
    // UTF-16 code-unit order, as `<` compares JavaScript strings.
    sorted.sort_by(|a, b| a.name.encode_utf16().cmp(b.name.encode_utf16()));
    let mut args = Vec::new();
    let mut outputs = Vec::new();
    for schema in &sorted {
        args.extend(doc_lines(Some(&Value::String(schema.description.clone())), 1));
        args.push(format!("{}{}: {};", pad(1), render_key(&schema.name), json_schema_to_ts(&schema.parameters, 1)));
        let output = if schema.name == "read_image" {
            "Image".to_owned()
        } else {
            format!("{}{}", if schema.name == "cua" { "Image | " } else { "" }, json_schema_to_ts(&schema.output, 1))
        };
        outputs.push(format!("{}{}: {output};", pad(1), render_key(&schema.name)));
    }
    let block = |name: &str, members: &[String]| {
        if members.is_empty() {
            format!("interface {name} {{}}")
        } else {
            format!("interface {name} {{\n{}\n}}", members.join("\n"))
        }
    };
    let declaration = [
        "declare class Image { private constructor(); readonly attachmentId: string; readonly path: string; readonly width: number; readonly height: number; }".to_owned(),
        "declare function inspect(...values: unknown[]): void;".to_owned(),
        block("ToolArgsMap", &args),
        block("ToolOutputMap", &outputs),
        "type ToolName = keyof ToolOutputMap".to_owned(),
        "declare class ToolCallError extends Error {\n  readonly name: \"ToolCallError\";\n  readonly toolName: ToolName;\n}".to_owned(),
        "declare const tools: {\n  [K in ToolName]: (args: ToolArgsMap[K]) => Promise<ToolOutputMap[K]>;\n}".to_owned(),
    ]
    .join("\n\n");
    let json_value = "type JsonValue = null | boolean | number | string | JsonValue[] | { [key: string]: JsonValue }";
    format!(
        "{}{}\n\n{PROGRAM_INSTRUCTIONS}\n\n```ts\n{json_value}\n\n{declaration}\n```",
        sdk_instructions(format),
        bash_example(&sorted)
    )
}

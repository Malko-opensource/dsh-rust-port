<<<<
/// `JSON.stringify(sortJsonValue(value))` with JavaScript's number text and
/// own-property order.
fn stringify_sorted(value: &Value, out: &mut String) {
====
/// `JSON.stringify(value)` (or, `sorted`, `JSON.stringify(sortJsonValue(value))`)
/// with JavaScript's number text and own-property order: array-index keys
/// first in ascending order, then the other keys in insertion order (sorted
/// by UTF-16 code units when `sorted`).
fn stringify_js(value: &Value, sorted: bool, out: &mut String) {
>>>>
<<<<
                stringify_sorted(item, out);
            }
            out.push(']');
====
                stringify_js(item, sorted, out);
            }
            out.push(']');
>>>>
<<<<
                // `sorted[key] = …` on `{}` never makes an own `__proto__`.
                if key == "__proto__" {
====
                // `sorted[key] = …` on `{}` never makes an own `__proto__`
                // (JSON.parse does, so an unsorted object keeps it).
                if sorted && key == "__proto__" {
>>>>
<<<<
            names.sort_by(|a, b| a.encode_utf16().cmp(b.encode_utf16()));
====
            if sorted {
                names.sort_by(|a, b| a.encode_utf16().cmp(b.encode_utf16()));
            }
>>>>
<<<<
                stringify_sorted(&record[key], out);
====
                stringify_js(&record[key], sorted, out);
>>>>
<<<<
    let mut out = String::new();
    stringify_sorted(arguments, &mut out);
    out
}
====
    let mut out = String::new();
    stringify_js(arguments, true, &mut out);
    out
}

/// `JSON.stringify(value)` of a JSON-parsed value.
pub fn js_stringify(value: &Value) -> String {
    let mut out = String::new();
    stringify_js(value, false, &mut out);
    out
}
>>>>

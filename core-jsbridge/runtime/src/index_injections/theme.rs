use super::{contract, IndexInjection, Placement};
use serde_json::Value;

fn normalize(value: &str) -> String {
    value
        .split(',')
        .filter_map(|piece| {
            let mut name = String::new();
            let mut space = false;
            for c in piece.chars() {
                if c <= '\u{1f}' || matches!(c, '"' | '\'' | '\\' | '<' | '>' | '\u{7f}') {
                    continue;
                }
                if (c as u32) <= u16::MAX as u32 && crate::js_text::space(&(c as u16)) {
                    space = !name.is_empty();
                    continue;
                }
                if space {
                    name.push(' ');
                    space = false;
                }
                name.push(c);
            }
            if name.is_empty() {
                return None;
            }
            if contract::GENERIC.contains(&name.to_lowercase().as_str()) {
                Some(name)
            } else {
                Some(format!("\"{name}\""))
            }
        })
        .collect::<Vec<_>>()
        .join(", ")
}
fn setter(out: &mut String, key: &str, value: &str) {
    let [start, between, end] = contract::SETTER;
    out.push_str(start);
    out.push_str(&serde_json::to_string(key).expect("string"));
    out.push_str(between);
    out.push_str(&serde_json::to_string(value).expect("string"));
    out.push_str(end);
}

pub(super) fn append(rows: &mut Vec<IndexInjection>, raw: Option<&Value>) -> Result<(), String> {
    let effective =
        crate::plugin_config::desktop_synced("packages/client/ui-theme/src/index.ts", raw)?
            .ok_or("desktop boot: theme configuration requires the plugin loader")?;
    let preference = effective["preference"]
        .as_str()
        .ok_or("desktop boot: missing theme preference")?;
    let style = match preference {
        "light" => contract::LIGHT_CSS,
        "dark" => contract::DARK_CSS,
        "system" => contract::SYSTEM_CSS,
        _ => return Err("desktop boot: invalid theme preference".into()),
    };
    let [start, middle, end] = contract::BODY;
    let mut text = String::from(start);
    text.push_str(&serde_json::to_string(preference).expect("string"));
    text.push_str(middle);
    for &(field, variable, min, max, _, _, _) in contract::ROLES {
        let size = effective[field]
            .as_f64()
            .filter(|n| n.fract() == 0.0 && *n >= min as f64 && *n <= max as f64)
            .ok_or_else(|| format!("desktop boot: invalid {field}"))?;
        setter(&mut text, variable, &format!("{}px", size as u64));
    }
    for &(_, _, _, _, _, field, variable) in contract::ROLES {
        let family = normalize(
            effective[field]
                .as_str()
                .ok_or_else(|| format!("desktop boot: invalid {field}"))?,
        );
        if !family.is_empty() {
            setter(&mut text, variable, &family);
        }
    }
    text.push_str(end);
    rows.push(IndexInjection::Style { text: style.into() });
    rows.push(IndexInjection::Script {
        placement: Placement::Body,
        text,
    });
    Ok(())
}

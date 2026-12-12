//! Display copy of roster presets (`packages/preset/agent-preset-registry/src/display.ts`):
//! shipped presets resolve through locale keys, user-authored metadata is never translated.

/// Locale keys of one shipped preset's name and description.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PresetLocaleKeys {
    pub name: &'static str,
    pub description: &'static str,
}

/// The shipped presets whose copy the dictionaries carry.
pub const BUILT_IN_PRESET_KEYS: [(&str, PresetLocaleKeys); 4] = [
    (
        "standard",
        PresetLocaleKeys {
            name: "presetStandardName",
            description: "presetStandardDescription",
        },
    ),
    (
        "ptc",
        PresetLocaleKeys {
            name: "presetPtcName",
            description: "presetPtcDescription",
        },
    ),
    (
        "minimal",
        PresetLocaleKeys {
            name: "presetMinimalName",
            description: "presetMinimalDescription",
        },
    ),
    (
        "cordis",
        PresetLocaleKeys {
            name: "presetCordisName",
            description: "presetCordisDescription",
        },
    ),
];

/// What the original's lookup `BUILT_IN_PRESET_KEYS[id]` finds: the copy keys of a shipped preset,
/// or, because that table is a plain object literal, an inherited `Object.prototype` member whose
/// `name` / `description` are then read as if they were keys (`None` = JavaScript `undefined`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PresetKeyLookup {
    pub name: Option<&'static str>,
    pub description: Option<&'static str>,
}

/// `Object.prototype` members by property name, with the `name` each one has: the functions
/// carry their function name (`constructor` is `Object`), `__proto__` is `Object.prototype`
/// itself, which has no `name`.
const OBJECT_PROTOTYPE_MEMBERS: [(&str, Option<&str>); 12] = [
    ("constructor", Some("Object")),
    ("__proto__", None),
    ("toString", Some("toString")),
    ("toLocaleString", Some("toLocaleString")),
    ("valueOf", Some("valueOf")),
    ("hasOwnProperty", Some("hasOwnProperty")),
    ("isPrototypeOf", Some("isPrototypeOf")),
    ("propertyIsEnumerable", Some("propertyIsEnumerable")),
    ("__defineGetter__", Some("__defineGetter__")),
    ("__defineSetter__", Some("__defineSetter__")),
    ("__lookupGetter__", Some("__lookupGetter__")),
    ("__lookupSetter__", Some("__lookupSetter__")),
];

/// The locale keys of a shipped preset id.
pub fn built_in_keys(id: &str) -> Option<PresetLocaleKeys> {
    BUILT_IN_PRESET_KEYS
        .iter()
        .find(|(key, _)| *key == id)
        .map(|(_, keys)| *keys)
}

/// `BUILT_IN_PRESET_KEYS[id]` with JavaScript property lookup, inherited members included.
pub fn lookup_keys(id: &str) -> Option<PresetKeyLookup> {
    if let Some(keys) = built_in_keys(id) {
        return Some(PresetKeyLookup {
            name: Some(keys.name),
            description: Some(keys.description),
        });
    }
    OBJECT_PROTOTYPE_MEMBERS
        .iter()
        .find(|(member, _)| *member == id)
        .map(|(_, name)| PresetKeyLookup {
            name: *name,
            description: None,
        })
}

/// `isBuiltInPreset`: a shipped preset id without a published name. `name_published` is whether
/// the roster row carries a `name` (any value other than `undefined`).
pub fn is_built_in_preset(id: &str, name_published: bool) -> bool {
    !name_published && lookup_keys(id).is_some()
}

/// Display copy: name and optional description.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PresetDisplayText {
    pub name: String,
    pub description: Option<String>,
}

/// `presetDisplayText`: localized copy for a shipped preset (through `t`, whose argument is the
/// copy key, `None` for the `undefined` an inherited member yields), otherwise the declaration's
/// own name (or its id) and description.
pub fn preset_display_text(
    id: &str,
    name: Option<&str>,
    description: Option<&str>,
    t: impl Fn(Option<&str>) -> String,
) -> PresetDisplayText {
    let keys = if is_built_in_preset(id, name.is_some()) {
        lookup_keys(id)
    } else {
        None
    };
    if let Some(keys) = keys {
        return PresetDisplayText {
            name: t(keys.name),
            description: Some(t(keys.description)),
        };
    }
    PresetDisplayText {
        name: name.unwrap_or(id).to_string(),
        description: description.map(str::to_string),
    }
}

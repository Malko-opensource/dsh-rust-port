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

fn is(id: &[u16], key: &str) -> bool {
    id.iter().copied().eq(key.encode_utf16())
}

/// The locale keys of a shipped preset id (UTF-16).
pub fn built_in_keys(id: &[u16]) -> Option<PresetLocaleKeys> {
    BUILT_IN_PRESET_KEYS
        .iter()
        .find(|(key, _)| is(id, key))
        .map(|(_, keys)| *keys)
}

/// `BUILT_IN_PRESET_KEYS[id]` with JavaScript property lookup, inherited members included.
pub fn lookup_keys(id: &[u16]) -> Option<PresetKeyLookup> {
    if let Some(keys) = built_in_keys(id) {
        return Some(PresetKeyLookup {
            name: Some(keys.name),
            description: Some(keys.description),
        });
    }
    super::js_ops::OBJECT_PROTOTYPE_MEMBERS
        .iter()
        .find(|(member, _)| is(id, member))
        .map(|(_, name)| PresetKeyLookup {
            name: *name,
            description: None,
        })
}

/// `isBuiltInPreset`: a shipped preset id without a published name. `name_published` is whether
/// the roster row carries a `name` (any value other than `undefined`).
pub fn is_built_in_preset(id: &[u16], name_published: bool) -> bool {
    !name_published && lookup_keys(id).is_some()
}

/// Display copy: name and optional description, UTF-16 (user-authored text is kept unit for
/// unit).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PresetDisplayText {
    pub name: Vec<u16>,
    pub description: Option<Vec<u16>>,
}

/// `presetDisplayText`: localized copy for a shipped preset (through `t`, whose argument is the
/// copy key, `None` for the `undefined` an inherited member yields), otherwise the declaration's
/// own name (or its id) and description.
pub fn preset_display_text(
    id: &[u16],
    name: Option<&[u16]>,
    description: Option<&[u16]>,
    t: impl Fn(Option<&str>) -> Vec<u16>,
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
        name: name.unwrap_or(id).to_vec(),
        description: description.map(<[u16]>::to_vec),
    }
}

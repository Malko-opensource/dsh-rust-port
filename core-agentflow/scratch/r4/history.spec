<<<<
                        .any(|(name, before)| *name == name_of(tool) && before.to_string() != tool.to_string())
====
                        .any(|(name, before)| *name == name_of(tool) && js_stringify(before) != js_stringify(tool))
>>>>

import os as _factory_os
# Parent folder of dsh-rust-port and dsh-rust-port-checks, from this file's location; run as text
# (python3 - / exec) it comes from DSH_FACTORY, which the calling shell script sets.
_factory_file = globals().get('__file__')
FACTORY = (_factory_os.path.realpath(_factory_os.path.join(_factory_os.path.dirname(_factory_os.path.abspath(_factory_file)), '../../..'))
           if _factory_file and _factory_os.path.isfile(_factory_file) else _factory_os.environ['DSH_FACTORY'])
"""Adds the product's shared runtime modules a leaf module reaches through `crate::` to a
rust-anything comparison crate, unformatted and unchanged (`#[rustfmt::skip]`), and extra
cached dependencies. Usage: add-includes.py <crate> [module|dep:name=version ...]"""
import os, re, sys
P = f"{FACTORY}/dsh-rust-port/runtime/src"
SHIMS = {
    "scalar_ops": f'#[path = "{P}/scalar_ops.rs"]\n#[allow(dead_code, clippy::all)]\n#[rustfmt::skip]\npub mod scalar_ops;\n'
                  '/// The product\'s `js_text` helpers the included modules import.\npub mod js_text {\n    pub use crate::port::leaf::js_ops::{trim, trim_end, trim_start};\n'
                  '    #[allow(dead_code)]\n    pub(crate) fn space(c: &u16) -> bool {\n        crate::port::leaf::js_ops::is_space(*c)\n    }\n}\n',
    "scalar_pattern": f'#[path = "{P}/scalar_pattern.rs"]\n#[allow(dead_code, clippy::all)]\n#[rustfmt::skip]\npub mod scalar_pattern;\n',
    "node_path": f'#[path = "{P}/native_path_ops.rs"]\n#[allow(dead_code, clippy::all)]\n#[rustfmt::skip]\npub mod native_path_ops;\n'
                 '#[path = "product/node_path.rs"]\n#[allow(dead_code, non_snake_case, clippy::all)]\n#[rustfmt::skip]\npub mod node_path;\n',
}
WIRE_TEXT = '''
/// The product's `WireText` (`runtime/src/wire.rs`): JavaScript UTF-16 code units.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct WireText(pub Vec<u16>);

impl From<&str> for WireText {
    fn from(s: &str) -> Self {
        Self(s.encode_utf16().collect())
    }
}
'''
crate, names = sys.argv[1], sys.argv[2:]
lib = crate + "/src/lib.rs"
s = open(lib).read()
deps = []
for n in names:
    if n.startswith("dep:"):
        deps.append(n[4:]); continue
    if n == "wire":
        w = crate + "/src/wire.rs"; t = open(w).read()
        if "pub struct WireText" not in t: open(w, "a").write(WIRE_TEXT)
        continue
    if f"pub mod {n};" in s or f"pub mod {n} {{" in s: continue
    s = s.replace("pub mod port;\n", "pub mod port;\n" + SHIMS[n], 1)
    if n == "node_path":
        os.makedirs(crate + "/src/product", exist_ok=True)
        for link, target in [("node_path.rs", f"{P}/node_path.rs"), ("generated.rs", f"{P}/node_path/generated.rs")]:
            l = f"{crate}/src/product/{link}"
            if not os.path.lexists(l): os.symlink(target, l)
open(lib, "w").write(s)
if deps:
    c = crate + "/Cargo.toml"; t = open(c).read()
    for d in deps:
        name, ver = d.split("=", 1)
        if not re.search(rf"^{re.escape(name)} =", t, re.M):
            t = t.replace("[dependencies]\n", f'[dependencies]\n{name} = "{ver}"\n', 1)
    open(c, "w").write(t)

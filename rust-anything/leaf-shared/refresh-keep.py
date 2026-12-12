"""`rust-anything refresh <crate>` that keeps this crate's own additions: the modules declared
between `pub mod port;` and `pub mod wire;` in src/lib.rs (product includes, probes), the
dependencies Cargo.toml gained, the WireText shim in src/wire.rs and the serde_json features.
Usage: refresh-keep.py <crate>"""
import re, subprocess, sys
crate = sys.argv[1].rstrip('/')
lib = f"{crate}/src/lib.rs"; cargo = f"{crate}/Cargo.toml"; wire = f"{crate}/src/wire.rs"
old_lib = open(lib).read(); old_cargo = open(cargo).read(); old_wire = open(wire).read()
block = old_lib[old_lib.index("pub mod port;\n") + len("pub mod port;\n"):old_lib.index("pub mod wire;")]
old_deps = old_cargo[old_cargo.index("[dependencies]\n") + 15:].split("\n\n")[0].splitlines()
subprocess.run(["node_modules/.bin/rust-anything", "refresh", crate], check=True)
s = open(lib).read()
if block.strip():
    s = s.replace("pub mod port;\n", "pub mod port;\n" + block, 1)
open(lib, "w").write(s)
c = open(cargo).read()
head, rest = c.split("[dependencies]\n", 1)
deps = rest.split("\n\n")[0].splitlines()
names = {d.split("=")[0].strip() for d in deps}
for d in old_deps:
    name = d.split("=")[0].strip()
    if name not in names:
        rest = rest.replace("\n", "\n" + d + "\n", 0) if False else d + "\n" + rest
    elif name == "serde_json" and d not in deps:
        rest = rest.replace(next(x for x in deps if x.split("=")[0].strip() == "serde_json"), d, 1)
open(cargo, "w").write(head + "[dependencies]\n" + rest)
if "pub struct WireText" in old_wire and "pub struct WireText" not in open(wire).read():
    open(wire, "a").write(old_wire[old_wire.index("\n/// The product's `WireText`"):])
print("kept", len(block.splitlines()), "lib lines;", "deps", [d.split('=')[0].strip() for d in old_deps if d.split('=')[0].strip() not in names])

#!/bin/sh
DSH_FACTORY=$(cd "$(dirname "$0")/../.." && pwd -P)  # parent folder of dsh-rust-port and dsh-rust-port-checks
# Build core-session's plugins/mod.rs from core-fs's (which mounts fs and the
# modules it needs: spill, shell, permissions), adding `session`.
C=$DSH_FACTORY/dsh-rust-port-checks/core-session
perl -0pe 's/pub mod captured;/pub mod session;\npub mod captured;/; s/(    if let Some\(plugin\) = interim::plugin\(name\))/    if let Some(plugin) = session::plugin(name) {\n        return Some(plugin);\n    }\n$1/' $DSH_FACTORY/dsh-rust-port-checks/core-fs/runtime/src/plugins/mod.rs > $C/runtime/src/plugins/mod.rs
grep -q '^pub mod session;' $C/runtime/src/plugins/mod.rs || echo "WARN: session mod line not inserted"
grep -q 'session::plugin(name)' $C/runtime/src/plugins/mod.rs || echo "WARN: session chain entry not inserted"

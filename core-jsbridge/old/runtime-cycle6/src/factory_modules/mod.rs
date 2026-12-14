use crate::factory_bindings::Definition;
pub mod factory_1ad5d6c85b72ab89;
pub mod factory_3ca3fdeca4bc9bd8;
pub mod factory_0a621e840e3569eb;
pub mod factory_b56a9afd0f2229e5;
pub mod factory_92971e4d65d2cc49;
pub mod factory_010abf0b7b3fe551;
pub mod factory_f276fe7c05376242;
pub mod factory_02c386efaad57ba3;
pub mod factory_0194b25b5adeafa6;
pub mod factory_ea7f7f5cc49f4df1;
pub mod factory_2d8ede8110ff433d;
pub mod factory_280ca538d6725139;
pub fn definition(path: &str) -> Option<&'static Definition> {
    match path {
        "packages/experimental/webworker-runtime/src/node/builtin_modules/mock/dns/promises.ts" => Some(&factory_1ad5d6c85b72ab89::DEFINITION),
        "packages/experimental/webworker-runtime/src/node/builtin_modules/mock/https.ts" => Some(&factory_3ca3fdeca4bc9bd8::DEFINITION),
        "packages/experimental/webworker-runtime/src/node/builtin_modules/mock/repl.ts" => Some(&factory_0a621e840e3569eb::DEFINITION),
        "packages/experimental/webworker-runtime/src/node/builtin_modules/mock/sqlite.ts" => Some(&factory_b56a9afd0f2229e5::DEFINITION),
        "packages/experimental/webworker-runtime/src/node/builtin_modules/mock/vm.ts" => Some(&factory_92971e4d65d2cc49::DEFINITION),
        "packages/experimental/webworker-runtime/src/node/builtin_modules/mock/worker_threads.ts" => Some(&factory_010abf0b7b3fe551::DEFINITION),
        "packages/experimental/webworker-runtime/src/node/external_packages/execa.ts" => Some(&factory_f276fe7c05376242::DEFINITION),
        "packages/experimental/webworker-runtime/src/node/external_packages/got.ts" => Some(&factory_02c386efaad57ba3::DEFINITION),
        "packages/experimental/webworker-runtime/src/node/external_packages/node-pty.ts" => Some(&factory_0194b25b5adeafa6::DEFINITION),
        "packages/experimental/webworker-runtime/src/node/external_packages/pi-coding-agent.ts" => Some(&factory_ea7f7f5cc49f4df1::DEFINITION),
        "packages/experimental/webworker-runtime/src/node/external_packages/sharp.ts" => Some(&factory_2d8ede8110ff433d::DEFINITION),
        "packages/experimental/webworker-runtime/src/node/notImplementedFail.ts" => Some(&factory_280ca538d6725139::DEFINITION),
        _ => None,
    }
}
pub fn registered_path(registry: &str, specifier: &str) -> Option<&'static str> {
    match (registry, specifier) {
        ("packages/experimental/webworker-runtime/src/node/builtins.ts", "sharp") => Some("packages/experimental/webworker-runtime/src/node/external_packages/sharp.ts"),
        ("packages/experimental/webworker-runtime/src/node/builtins.ts", "node-pty") => Some("packages/experimental/webworker-runtime/src/node/external_packages/node-pty.ts"),
        ("packages/experimental/webworker-runtime/src/node/builtins.ts", "execa") => Some("packages/experimental/webworker-runtime/src/node/external_packages/execa.ts"),
        ("packages/experimental/webworker-runtime/src/node/builtins.ts", "got") => Some("packages/experimental/webworker-runtime/src/node/external_packages/got.ts"),
        ("packages/experimental/webworker-runtime/src/node/builtins.ts", "@earendil-works/pi-coding-agent") => Some("packages/experimental/webworker-runtime/src/node/external_packages/pi-coding-agent.ts"),
        ("packages/experimental/webworker-runtime/src/node/builtins.ts", "dns/promises") => Some("packages/experimental/webworker-runtime/src/node/builtin_modules/mock/dns/promises.ts"),
        ("packages/experimental/webworker-runtime/src/node/builtins.ts", "node:dns/promises") => Some("packages/experimental/webworker-runtime/src/node/builtin_modules/mock/dns/promises.ts"),
        ("packages/experimental/webworker-runtime/src/node/builtins.ts", "https") => Some("packages/experimental/webworker-runtime/src/node/builtin_modules/mock/https.ts"),
        ("packages/experimental/webworker-runtime/src/node/builtins.ts", "node:https") => Some("packages/experimental/webworker-runtime/src/node/builtin_modules/mock/https.ts"),
        ("packages/experimental/webworker-runtime/src/node/builtins.ts", "repl") => Some("packages/experimental/webworker-runtime/src/node/builtin_modules/mock/repl.ts"),
        ("packages/experimental/webworker-runtime/src/node/builtins.ts", "node:repl") => Some("packages/experimental/webworker-runtime/src/node/builtin_modules/mock/repl.ts"),
        ("packages/experimental/webworker-runtime/src/node/builtins.ts", "sqlite") => Some("packages/experimental/webworker-runtime/src/node/builtin_modules/mock/sqlite.ts"),
        ("packages/experimental/webworker-runtime/src/node/builtins.ts", "node:sqlite") => Some("packages/experimental/webworker-runtime/src/node/builtin_modules/mock/sqlite.ts"),
        ("packages/experimental/webworker-runtime/src/node/builtins.ts", "vm") => Some("packages/experimental/webworker-runtime/src/node/builtin_modules/mock/vm.ts"),
        ("packages/experimental/webworker-runtime/src/node/builtins.ts", "node:vm") => Some("packages/experimental/webworker-runtime/src/node/builtin_modules/mock/vm.ts"),
        ("packages/experimental/webworker-runtime/src/node/builtins.ts", "worker_threads") => Some("packages/experimental/webworker-runtime/src/node/builtin_modules/mock/worker_threads.ts"),
        ("packages/experimental/webworker-runtime/src/node/builtins.ts", "node:worker_threads") => Some("packages/experimental/webworker-runtime/src/node/builtin_modules/mock/worker_threads.ts"),
        _ => None,
    }
}

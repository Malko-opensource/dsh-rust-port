use crate::factory_bindings::{Definition, Expr as E};
pub static DEFINITION: Definition = Definition {
    path: "packages/experimental/webworker-runtime/src/node/builtin_modules/mock/sqlite.ts",
    imports: &["packages/experimental/webworker-runtime/src/node/notImplementedFail.ts"],
    bindings: &[
        ("MODULE", E::Text(&[110, 111, 100, 101, 58, 115, 113, 108, 105, 116, 101])),
        ("DatabaseSync", E::Invoke(&E::External("packages/experimental/webworker-runtime/src/node/notImplementedFail.ts", "notImplementedFail"), &E::Local("MODULE"), &E::Text(&[68, 97, 116, 97, 98, 97, 115, 101, 83, 121, 110, 99]))),
        ("StatementSync", E::Invoke(&E::External("packages/experimental/webworker-runtime/src/node/notImplementedFail.ts", "notImplementedFail"), &E::Local("MODULE"), &E::Text(&[83, 116, 97, 116, 101, 109, 101, 110, 116, 83, 121, 110, 99]))),
        ("backup", E::DirectRefusal("backup", &E::External("packages/experimental/webworker-runtime/src/node/notImplementedFail.ts", "notAvailableError"), &E::Local("MODULE"), &E::Text(&[98, 97, 99, 107, 117, 112]))),
        ("__esModule", E::Bool(true)),
        ("default", E::Object(&[("DatabaseSync", E::Local("DatabaseSync")), ("StatementSync", E::Local("StatementSync")), ("backup", E::Local("backup"))])),
    ],
    exports: &[("DatabaseSync", "DatabaseSync"), ("StatementSync", "StatementSync"), ("backup", "backup"), ("__esModule", "__esModule"), ("default", "default")],
};

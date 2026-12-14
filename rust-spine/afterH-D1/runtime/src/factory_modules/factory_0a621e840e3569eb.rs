use crate::factory_bindings::{Definition, Expr as E};
pub static DEFINITION: Definition = Definition {
    path: "packages/experimental/webworker-runtime/src/node/builtin_modules/mock/repl.ts",
    imports: &["packages/experimental/webworker-runtime/src/node/notImplementedFail.ts"],
    bindings: &[
        ("start", E::Invoke(&E::External("packages/experimental/webworker-runtime/src/node/notImplementedFail.ts", "notImplementedFail"), &E::Text(&[110, 111, 100, 101, 58, 114, 101, 112, 108]), &E::Text(&[115, 116, 97, 114, 116]))),
        ("__esModule", E::Bool(true)),
        ("default", E::Object(&[("start", E::Local("start"))])),
    ],
    exports: &[("start", "start"), ("__esModule", "__esModule"), ("default", "default")],
};

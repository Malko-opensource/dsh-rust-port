use crate::factory_bindings::{Definition, Expr as E};
pub static DEFINITION: Definition = Definition {
    path: "packages/experimental/webworker-runtime/src/node/builtin_modules/mock/https.ts",
    imports: &["packages/experimental/webworker-runtime/src/node/notImplementedFail.ts"],
    bindings: &[
        ("createServer", E::DirectRefusal("createServer", &E::External("packages/experimental/webworker-runtime/src/node/notImplementedFail.ts", "notAvailableError"), &E::Text(&[110, 111, 100, 101, 58, 104, 116, 116, 112, 115]), &E::Text(&[99, 114, 101, 97, 116, 101, 83, 101, 114, 118, 101, 114]))),
        ("__esModule", E::Bool(true)),
        ("default", E::Object(&[("createServer", E::Local("createServer"))])),
    ],
    exports: &[("createServer", "createServer"), ("__esModule", "__esModule"), ("default", "default")],
};

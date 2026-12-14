use crate::factory_bindings::{Definition, Expr as E};
pub static DEFINITION: Definition = Definition {
    path: "packages/experimental/webworker-runtime/src/node/builtin_modules/mock/dns/promises.ts",
    imports: &["packages/experimental/webworker-runtime/src/node/notImplementedFail.ts"],
    bindings: &[
        ("MODULE", E::Text(&[110, 111, 100, 101, 58, 100, 110, 115, 47, 112, 114, 111, 109, 105, 115, 101, 115])),
        ("lookup", E::Invoke(&E::External("packages/experimental/webworker-runtime/src/node/notImplementedFail.ts", "notImplementedFail"), &E::Local("MODULE"), &E::Text(&[108, 111, 111, 107, 117, 112]))),
        ("__esModule", E::Bool(true)),
        ("default", E::Object(&[("lookup", E::Local("lookup"))])),
    ],
    exports: &[("lookup", "lookup"), ("__esModule", "__esModule"), ("default", "default")],
};

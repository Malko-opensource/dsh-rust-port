use crate::factory_bindings::{Definition, Expr as E};
pub static DEFINITION: Definition = Definition {
    path: "packages/experimental/webworker-runtime/src/node/external_packages/node-pty.ts",
    imports: &["packages/experimental/webworker-runtime/src/node/notImplementedFail.ts"],
    bindings: &[
        ("MODULE", E::Text(&[110, 111, 100, 101, 45, 112, 116, 121])),
        ("spawn", E::Invoke(&E::External("packages/experimental/webworker-runtime/src/node/notImplementedFail.ts", "notImplementedFail"), &E::Local("MODULE"), &E::Text(&[115, 112, 97, 119, 110]))),
        ("open", E::Invoke(&E::External("packages/experimental/webworker-runtime/src/node/notImplementedFail.ts", "notImplementedFail"), &E::Local("MODULE"), &E::Text(&[111, 112, 101, 110]))),
        ("__esModule", E::Bool(true)),
        ("default", E::Object(&[("spawn", E::Local("spawn")), ("open", E::Local("open"))])),
    ],
    exports: &[("spawn", "spawn"), ("open", "open"), ("__esModule", "__esModule"), ("default", "default")],
};

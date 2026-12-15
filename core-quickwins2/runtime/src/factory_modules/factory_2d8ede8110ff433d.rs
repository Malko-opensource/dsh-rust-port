use crate::factory_bindings::{Definition, Expr as E};
pub static DEFINITION: Definition = Definition {
    path: "packages/experimental/webworker-runtime/src/node/external_packages/sharp.ts",
    imports: &["packages/experimental/webworker-runtime/src/node/notImplementedFail.ts"],
    bindings: &[
        ("sharp", E::Invoke(&E::External("packages/experimental/webworker-runtime/src/node/notImplementedFail.ts", "notImplementedFail"), &E::Text(&[115, 104, 97, 114, 112]), &E::Text(&[100, 101, 102, 97, 117, 108, 116]))),
        ("__esModule", E::Bool(true)),
        ("default", E::Local("sharp")),
    ],
    exports: &[("__esModule", "__esModule"), ("default", "default")],
};

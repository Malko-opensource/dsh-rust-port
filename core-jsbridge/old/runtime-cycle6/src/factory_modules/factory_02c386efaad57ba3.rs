use crate::factory_bindings::{Definition, Expr as E};
pub static DEFINITION: Definition = Definition {
    path: "packages/experimental/webworker-runtime/src/node/external_packages/got.ts",
    imports: &["packages/experimental/webworker-runtime/src/node/notImplementedFail.ts"],
    bindings: &[
        ("__esModule", E::Bool(true)),
        ("got", E::Object(&[("post", E::Invoke(&E::External("packages/experimental/webworker-runtime/src/node/notImplementedFail.ts", "notImplementedFail"), &E::Text(&[103, 111, 116]), &E::Text(&[112, 111, 115, 116])))])),
        ("default", E::Local("got")),
    ],
    exports: &[("__esModule", "__esModule"), ("default", "default")],
};

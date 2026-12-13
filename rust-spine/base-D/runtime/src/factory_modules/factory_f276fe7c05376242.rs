use crate::factory_bindings::{Definition, Expr as E};
pub static DEFINITION: Definition = Definition {
    path: "packages/experimental/webworker-runtime/src/node/external_packages/execa.ts",
    imports: &["packages/experimental/webworker-runtime/src/node/notImplementedFail.ts"],
    bindings: &[
        ("execa", E::Invoke(&E::External("packages/experimental/webworker-runtime/src/node/notImplementedFail.ts", "notImplementedFail"), &E::Text(&[101, 120, 101, 99, 97]), &E::Text(&[101, 120, 101, 99, 97]))),
    ],
    exports: &[("execa", "execa")],
};

use crate::factory_bindings::{Definition, Expr as E};
pub static DEFINITION: Definition = Definition {
    path: "packages/experimental/webworker-runtime/src/node/builtin_modules/mock/vm.ts",
    imports: &["packages/experimental/webworker-runtime/src/node/notImplementedFail.ts"],
    bindings: &[
        ("MODULE", E::Text(&[110, 111, 100, 101, 58, 118, 109])),
        ("Script", E::Invoke(&E::External("packages/experimental/webworker-runtime/src/node/notImplementedFail.ts", "notImplementedFail"), &E::Local("MODULE"), &E::Text(&[83, 99, 114, 105, 112, 116]))),
        ("createContext", E::Invoke(&E::External("packages/experimental/webworker-runtime/src/node/notImplementedFail.ts", "notImplementedFail"), &E::Local("MODULE"), &E::Text(&[99, 114, 101, 97, 116, 101, 67, 111, 110, 116, 101, 120, 116]))),
        ("runInContext", E::Invoke(&E::External("packages/experimental/webworker-runtime/src/node/notImplementedFail.ts", "notImplementedFail"), &E::Local("MODULE"), &E::Text(&[114, 117, 110, 73, 110, 67, 111, 110, 116, 101, 120, 116]))),
        ("runInNewContext", E::Invoke(&E::External("packages/experimental/webworker-runtime/src/node/notImplementedFail.ts", "notImplementedFail"), &E::Local("MODULE"), &E::Text(&[114, 117, 110, 73, 110, 78, 101, 119, 67, 111, 110, 116, 101, 120, 116]))),
        ("runInThisContext", E::Invoke(&E::External("packages/experimental/webworker-runtime/src/node/notImplementedFail.ts", "notImplementedFail"), &E::Local("MODULE"), &E::Text(&[114, 117, 110, 73, 110, 84, 104, 105, 115, 67, 111, 110, 116, 101, 120, 116]))),
        ("isContext", E::Invoke(&E::External("packages/experimental/webworker-runtime/src/node/notImplementedFail.ts", "notImplementedFail"), &E::Local("MODULE"), &E::Text(&[105, 115, 67, 111, 110, 116, 101, 120, 116]))),
        ("__esModule", E::Bool(true)),
        ("default", E::Object(&[("Script", E::Local("Script")), ("createContext", E::Local("createContext")), ("runInContext", E::Local("runInContext")), ("runInNewContext", E::Local("runInNewContext")), ("runInThisContext", E::Local("runInThisContext")), ("isContext", E::Local("isContext"))])),
    ],
    exports: &[("Script", "Script"), ("createContext", "createContext"), ("runInContext", "runInContext"), ("runInNewContext", "runInNewContext"), ("runInThisContext", "runInThisContext"), ("isContext", "isContext"), ("__esModule", "__esModule"), ("default", "default")],
};

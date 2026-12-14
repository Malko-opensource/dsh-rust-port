use crate::factory_bindings::{Definition, Expr as E};
pub static DEFINITION: Definition = Definition {
    path: "packages/experimental/webworker-runtime/src/node/builtin_modules/mock/worker_threads.ts",
    imports: &["packages/experimental/webworker-runtime/src/node/notImplementedFail.ts"],
    bindings: &[
        ("MODULE", E::Text(&[110, 111, 100, 101, 58, 119, 111, 114, 107, 101, 114, 95, 116, 104, 114, 101, 97, 100, 115])),
        ("Worker", E::Invoke(&E::External("packages/experimental/webworker-runtime/src/node/notImplementedFail.ts", "notImplementedFail"), &E::Local("MODULE"), &E::Text(&[87, 111, 114, 107, 101, 114]))),
        ("isMainThread", E::Bool(true)),
        ("threadId", E::Number(f64::from_bits(0x0000000000000000))),
        ("parentPort", E::Null),
        ("workerData", E::Undefined),
        ("MessageChannel", E::Invoke(&E::External("packages/experimental/webworker-runtime/src/node/notImplementedFail.ts", "notImplementedFail"), &E::Local("MODULE"), &E::Text(&[77, 101, 115, 115, 97, 103, 101, 67, 104, 97, 110, 110, 101, 108]))),
        ("MessagePort", E::Invoke(&E::External("packages/experimental/webworker-runtime/src/node/notImplementedFail.ts", "notImplementedFail"), &E::Local("MODULE"), &E::Text(&[77, 101, 115, 115, 97, 103, 101, 80, 111, 114, 116]))),
        ("markAsUntransferable", E::Invoke(&E::External("packages/experimental/webworker-runtime/src/node/notImplementedFail.ts", "notImplementedFail"), &E::Local("MODULE"), &E::Text(&[109, 97, 114, 107, 65, 115, 85, 110, 116, 114, 97, 110, 115, 102, 101, 114, 97, 98, 108, 101]))),
        ("receiveMessageOnPort", E::Invoke(&E::External("packages/experimental/webworker-runtime/src/node/notImplementedFail.ts", "notImplementedFail"), &E::Local("MODULE"), &E::Text(&[114, 101, 99, 101, 105, 118, 101, 77, 101, 115, 115, 97, 103, 101, 79, 110, 80, 111, 114, 116]))),
        ("__esModule", E::Bool(true)),
        ("default", E::Object(&[("Worker", E::Local("Worker")), ("isMainThread", E::Local("isMainThread")), ("threadId", E::Local("threadId")), ("parentPort", E::Local("parentPort")), ("workerData", E::Local("workerData")), ("MessageChannel", E::Local("MessageChannel")), ("MessagePort", E::Local("MessagePort")), ("markAsUntransferable", E::Local("markAsUntransferable")), ("receiveMessageOnPort", E::Local("receiveMessageOnPort"))])),
    ],
    exports: &[("Worker", "Worker"), ("isMainThread", "isMainThread"), ("threadId", "threadId"), ("parentPort", "parentPort"), ("workerData", "workerData"), ("MessageChannel", "MessageChannel"), ("MessagePort", "MessagePort"), ("markAsUntransferable", "markAsUntransferable"), ("receiveMessageOnPort", "receiveMessageOnPort"), ("__esModule", "__esModule"), ("default", "default")],
};

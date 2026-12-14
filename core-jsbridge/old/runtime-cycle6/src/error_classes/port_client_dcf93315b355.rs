#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_imports)]
use super::{ClassInstance, ClassTag, NativeCause, NativeError, NativeErrorConstructor, WireText, join_text};
pub static C_TransportClosedError: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/sdk/client/src/client.ts", "TransportClosedError", &super::ERROR_CONSTRUCTOR,
    |args, _cause| (args.len() == 1).then(|| TransportClosedError(&args[0])),
);
pub enum Tag_TransportClosedError {}
impl ClassTag for Tag_TransportClosedError { fn constructor() -> &'static NativeErrorConstructor { &C_TransportClosedError } }
pub type T_TransportClosedError<'a> = ClassInstance<'a, Tag_TransportClosedError>;
pub fn TransportClosedError(p0: &WireText) -> NativeError {
    NativeError::registered(
        &C_TransportClosedError, false,
        p0.clone(), None,
        [
            ("name", Some(WireText::from("TransportClosedError"))),
        ],
    )
}
pub static C_RequestTimeoutError: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/sdk/client/src/client.ts", "RequestTimeoutError", &super::ERROR_CONSTRUCTOR,
    |args, _cause| (args.len() == 1).then(|| RequestTimeoutError(&args[0])),
);
pub enum Tag_RequestTimeoutError {}
impl ClassTag for Tag_RequestTimeoutError { fn constructor() -> &'static NativeErrorConstructor { &C_RequestTimeoutError } }
pub type T_RequestTimeoutError<'a> = ClassInstance<'a, Tag_RequestTimeoutError>;
pub fn RequestTimeoutError(p0: &WireText) -> NativeError {
    NativeError::registered(
        &C_RequestTimeoutError, false,
        p0.clone(), None,
        [
            ("name", Some(WireText::from("RequestTimeoutError"))),
        ],
    )
}
pub static C_SdkProtocolError: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/sdk/client/src/client.ts", "SdkProtocolError", &super::ERROR_CONSTRUCTOR,
    |args, _cause| (args.len() == 1).then(|| SdkProtocolError(&args[0])),
);
pub enum Tag_SdkProtocolError {}
impl ClassTag for Tag_SdkProtocolError { fn constructor() -> &'static NativeErrorConstructor { &C_SdkProtocolError } }
pub type T_SdkProtocolError<'a> = ClassInstance<'a, Tag_SdkProtocolError>;
pub fn SdkProtocolError(p0: &WireText) -> NativeError {
    NativeError::registered(
        &C_SdkProtocolError, false,
        p0.clone(), None,
        [
            ("name", Some(WireText::from("SdkProtocolError"))),
        ],
    )
}

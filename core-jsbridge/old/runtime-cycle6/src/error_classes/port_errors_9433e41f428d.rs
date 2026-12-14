#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_imports)]
use super::{ClassInstance, ClassTag, NativeCause, NativeError, NativeErrorConstructor, WireText, join_text};
pub static C_SessionPersistenceNotFoundError: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/session/session-persistence/src/errors.ts", "SessionPersistenceNotFoundError", &super::ERROR_CONSTRUCTOR,
    |args, _cause| (args.len() == 1).then(|| SessionPersistenceNotFoundError(&args[0])),
);
pub enum Tag_SessionPersistenceNotFoundError {}
impl ClassTag for Tag_SessionPersistenceNotFoundError { fn constructor() -> &'static NativeErrorConstructor { &C_SessionPersistenceNotFoundError } }
pub type T_SessionPersistenceNotFoundError<'a> = ClassInstance<'a, Tag_SessionPersistenceNotFoundError>;
pub fn SessionPersistenceNotFoundError(p0: &WireText) -> NativeError {
    NativeError::registered(
        &C_SessionPersistenceNotFoundError, false,
        join_text([WireText::from("session \""), p0.clone(), WireText::from("\" not found")]), None,
        [
            ("sessionId", Some(p0.clone())),
            ("name", Some(WireText::from("SessionPersistenceNotFoundError"))),
        ],
    )
}
pub static C_SessionAlreadyExistsError: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/session/session-persistence/src/errors.ts", "SessionAlreadyExistsError", &super::ERROR_CONSTRUCTOR,
    |args, _cause| (args.len() == 1).then(|| SessionAlreadyExistsError(&args[0])),
);
pub enum Tag_SessionAlreadyExistsError {}
impl ClassTag for Tag_SessionAlreadyExistsError { fn constructor() -> &'static NativeErrorConstructor { &C_SessionAlreadyExistsError } }
pub type T_SessionAlreadyExistsError<'a> = ClassInstance<'a, Tag_SessionAlreadyExistsError>;
pub fn SessionAlreadyExistsError(p0: &WireText) -> NativeError {
    NativeError::registered(
        &C_SessionAlreadyExistsError, false,
        join_text([WireText::from("session \""), p0.clone(), WireText::from("\" already exists")]), None,
        [
            ("sessionId", Some(p0.clone())),
            ("name", Some(WireText::from("SessionAlreadyExistsError"))),
        ],
    )
}
pub static C_SessionAlreadyOwnedError: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/session/session-persistence/src/errors.ts", "SessionAlreadyOwnedError", &super::ERROR_CONSTRUCTOR,
    |args, _cause| (args.len() == 1).then(|| SessionAlreadyOwnedError(&args[0])),
);
pub enum Tag_SessionAlreadyOwnedError {}
impl ClassTag for Tag_SessionAlreadyOwnedError { fn constructor() -> &'static NativeErrorConstructor { &C_SessionAlreadyOwnedError } }
pub type T_SessionAlreadyOwnedError<'a> = ClassInstance<'a, Tag_SessionAlreadyOwnedError>;
pub fn SessionAlreadyOwnedError(p0: &WireText) -> NativeError {
    NativeError::registered(
        &C_SessionAlreadyOwnedError, false,
        join_text([WireText::from("session \""), p0.clone(), WireText::from("\" is already owned by an active write handle")]), None,
        [
            ("sessionId", Some(p0.clone())),
            ("name", Some(WireText::from("SessionAlreadyOwnedError"))),
        ],
    )
}
pub static C_SessionReadOnlyError: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/session/session-persistence/src/errors.ts", "SessionReadOnlyError", &super::ERROR_CONSTRUCTOR,
    |args, _cause| (args.len() == 2).then(|| SessionReadOnlyError(&args[0], &args[1])),
);
pub enum Tag_SessionReadOnlyError {}
impl ClassTag for Tag_SessionReadOnlyError { fn constructor() -> &'static NativeErrorConstructor { &C_SessionReadOnlyError } }
pub type T_SessionReadOnlyError<'a> = ClassInstance<'a, Tag_SessionReadOnlyError>;
pub fn SessionReadOnlyError(p0: &WireText, p1: &WireText) -> NativeError {
    NativeError::registered(
        &C_SessionReadOnlyError, false,
        join_text([WireText::from("session \""), p0.clone(), WireText::from("\": "), p1.clone(), WireText::from(" is not available on a read handle")]), None,
        [
            ("sessionId", Some(p0.clone())),
            ("name", Some(WireText::from("SessionReadOnlyError"))),
        ],
    )
}
pub static C_SessionOwnershipLostError: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/session/session-persistence/src/errors.ts", "SessionOwnershipLostError", &super::ERROR_CONSTRUCTOR,
    |args, _cause| (args.len() == 1).then(|| SessionOwnershipLostError(&args[0])),
);
pub enum Tag_SessionOwnershipLostError {}
impl ClassTag for Tag_SessionOwnershipLostError { fn constructor() -> &'static NativeErrorConstructor { &C_SessionOwnershipLostError } }
pub type T_SessionOwnershipLostError<'a> = ClassInstance<'a, Tag_SessionOwnershipLostError>;
pub fn SessionOwnershipLostError(p0: &WireText) -> NativeError {
    NativeError::registered(
        &C_SessionOwnershipLostError, false,
        join_text([WireText::from("session \""), p0.clone(), WireText::from("\": write ownership was lost; close this handle and reopen")]), None,
        [
            ("sessionId", Some(p0.clone())),
            ("name", Some(WireText::from("SessionOwnershipLostError"))),
        ],
    )
}
pub static C_SessionHandleClosedError: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/session/session-persistence/src/errors.ts", "SessionHandleClosedError", &super::ERROR_CONSTRUCTOR,
    |args, _cause| (args.len() == 2).then(|| SessionHandleClosedError(&args[0], &args[1])),
);
pub enum Tag_SessionHandleClosedError {}
impl ClassTag for Tag_SessionHandleClosedError { fn constructor() -> &'static NativeErrorConstructor { &C_SessionHandleClosedError } }
pub type T_SessionHandleClosedError<'a> = ClassInstance<'a, Tag_SessionHandleClosedError>;
pub fn SessionHandleClosedError(p0: &WireText, p1: &WireText) -> NativeError {
    NativeError::registered(
        &C_SessionHandleClosedError, false,
        join_text([WireText::from("session \""), p0.clone(), WireText::from("\": "), p1.clone(), WireText::from(" on a closed handle")]), None,
        [
            ("sessionId", Some(p0.clone())),
            ("name", Some(WireText::from("SessionHandleClosedError"))),
        ],
    )
}
pub static C_SessionPersistenceCorruptionError: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/session/session-persistence/src/errors.ts", "SessionPersistenceCorruptionError", &super::ERROR_CONSTRUCTOR,
    |args, cause| (args.len() == 1).then(|| SessionPersistenceCorruptionError(&args[0], cause)),
);
pub enum Tag_SessionPersistenceCorruptionError {}
impl ClassTag for Tag_SessionPersistenceCorruptionError { fn constructor() -> &'static NativeErrorConstructor { &C_SessionPersistenceCorruptionError } }
pub type T_SessionPersistenceCorruptionError<'a> = ClassInstance<'a, Tag_SessionPersistenceCorruptionError>;
pub fn SessionPersistenceCorruptionError(p0: &WireText, p1: Option<NativeCause>) -> NativeError {
    NativeError::registered(
        &C_SessionPersistenceCorruptionError, false,
        p0.clone(), p1,
        [
            ("name", Some(WireText::from("SessionPersistenceCorruptionError"))),
        ],
    )
}

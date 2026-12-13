#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_RuntimeStackTrace {
    identity: std::rc::Rc<()>,
    f_description: super::MaybeMissing<crate::wire::WireText>,
    f_callFrames: super::ReadonlyArray<crate::public_types::port_errors_4e5a8234812e::T_RuntimeCallFrame>,
    f_parent: super::MaybeMissing<crate::public_types::port_errors_4e5a8234812e::T_RuntimeStackTrace>,
}
#[derive(Clone)] pub struct T_RuntimeStackTrace(std::rc::Rc<std::cell::RefCell<D_RuntimeStackTrace>>);
impl T_RuntimeStackTrace {
    pub fn new(f_description: super::MaybeMissing<crate::wire::WireText>, f_callFrames: super::ReadonlyArray<crate::public_types::port_errors_4e5a8234812e::T_RuntimeCallFrame>, f_parent: super::MaybeMissing<crate::public_types::port_errors_4e5a8234812e::T_RuntimeStackTrace>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_RuntimeStackTrace{identity: std::rc::Rc::new(()), f_description, f_callFrames, f_parent})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_description(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_description.clone()}
    pub fn f_callFrames(&self)->super::ReadonlyArray<crate::public_types::port_errors_4e5a8234812e::T_RuntimeCallFrame>{self.0.borrow().f_callFrames.clone()}
    pub fn f_parent(&self)->super::MaybeMissing<crate::public_types::port_errors_4e5a8234812e::T_RuntimeStackTrace>{self.0.borrow().f_parent.clone()}
}

struct D_RuntimeCallFrame {
    identity: std::rc::Rc<()>,
    f_functionName: crate::wire::WireText,
    f_scriptKey: super::MaybeMissing<crate::public_types::port_ids_3b62ccdb4536::T_RuntimeScriptKey>,
    f_url: crate::wire::WireText,
    f_lineNumber: f64,
    f_columnNumber: f64,
}
#[derive(Clone)] pub struct T_RuntimeCallFrame(std::rc::Rc<std::cell::RefCell<D_RuntimeCallFrame>>);
impl T_RuntimeCallFrame {
    pub fn new(f_functionName: crate::wire::WireText, f_scriptKey: super::MaybeMissing<crate::public_types::port_ids_3b62ccdb4536::T_RuntimeScriptKey>, f_url: crate::wire::WireText, f_lineNumber: f64, f_columnNumber: f64)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_RuntimeCallFrame{identity: std::rc::Rc::new(()), f_functionName, f_scriptKey, f_url, f_lineNumber, f_columnNumber})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_functionName(&self)->crate::wire::WireText{self.0.borrow().f_functionName.clone()}
    pub fn f_scriptKey(&self)->super::MaybeMissing<crate::public_types::port_ids_3b62ccdb4536::T_RuntimeScriptKey>{self.0.borrow().f_scriptKey.clone()}
    pub fn f_url(&self)->crate::wire::WireText{self.0.borrow().f_url.clone()}
    pub fn f_lineNumber(&self)->f64{self.0.borrow().f_lineNumber.clone()}
    pub fn f_columnNumber(&self)->f64{self.0.borrow().f_columnNumber.clone()}
}
pub struct F_RuntimeCallFrame {
    f_functionName: crate::wire::WireText,
    f_scriptKey: super::MaybeMissing<crate::public_types::port_ids_3b62ccdb4536::T_RuntimeScriptKey>,
    f_url: crate::wire::WireText,
    f_lineNumber: f64,
    f_columnNumber: f64,
}
impl F_RuntimeCallFrame {
    pub fn new(f_functionName: crate::wire::WireText, f_scriptKey: super::MaybeMissing<crate::public_types::port_ids_3b62ccdb4536::T_RuntimeScriptKey>, f_url: crate::wire::WireText, f_lineNumber: f64, f_columnNumber: f64)->Self{Self{f_functionName, f_scriptKey, f_url, f_lineNumber, f_columnNumber}}
    pub fn f_functionName(&self)->&crate::wire::WireText{&self.f_functionName}
    pub fn f_scriptKey(&self)->&super::MaybeMissing<crate::public_types::port_ids_3b62ccdb4536::T_RuntimeScriptKey>{&self.f_scriptKey}
    pub fn f_url(&self)->&crate::wire::WireText{&self.f_url}
    pub fn f_lineNumber(&self)->&f64{&self.f_lineNumber}
    pub fn f_columnNumber(&self)->&f64{&self.f_columnNumber}
}

struct D_RuntimeExceptionDetails<P_0: super::StringValue> {
    identity: std::rc::Rc<()>,
    f_text: crate::wire::WireText,
    f_lineNumber: f64,
    f_columnNumber: f64,
    f_url: super::MaybeMissing<crate::wire::WireText>,
    f_stackTrace: super::MaybeMissing<crate::public_types::port_errors_4e5a8234812e::T_RuntimeStackTrace>,
    f_exception: super::MaybeMissing<crate::public_types::port_remote_object_5310cce89f91::T_RuntimeRemoteObject<P_0>>,
}
#[derive(Clone)] pub struct T_RuntimeExceptionDetails<P_0: super::StringValue>(std::rc::Rc<std::cell::RefCell<D_RuntimeExceptionDetails<P_0>>>);
impl<P_0: super::StringValue> T_RuntimeExceptionDetails<P_0> {
    pub fn new(f_text: crate::wire::WireText, f_lineNumber: f64, f_columnNumber: f64, f_url: super::MaybeMissing<crate::wire::WireText>, f_stackTrace: super::MaybeMissing<crate::public_types::port_errors_4e5a8234812e::T_RuntimeStackTrace>, f_exception: super::MaybeMissing<crate::public_types::port_remote_object_5310cce89f91::T_RuntimeRemoteObject<P_0>>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_RuntimeExceptionDetails{identity: std::rc::Rc::new(()), f_text, f_lineNumber, f_columnNumber, f_url, f_stackTrace, f_exception})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_text(&self)->crate::wire::WireText{self.0.borrow().f_text.clone()}
    pub fn f_lineNumber(&self)->f64{self.0.borrow().f_lineNumber.clone()}
    pub fn f_columnNumber(&self)->f64{self.0.borrow().f_columnNumber.clone()}
    pub fn f_url(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_url.clone()}
    pub fn f_stackTrace(&self)->super::MaybeMissing<crate::public_types::port_errors_4e5a8234812e::T_RuntimeStackTrace>{self.0.borrow().f_stackTrace.clone()}
    pub fn f_exception(&self)->super::MaybeMissing<crate::public_types::port_remote_object_5310cce89f91::T_RuntimeRemoteObject<P_0>>{self.0.borrow().f_exception.clone()}
}

pub type G_791f491ad8eb0e45377e877e6a30ae29f9cd2e5fb27b63630ba60861b67bc3b7 = crate::public_types::port_errors_4e5a8234812e::T_RuntimeExceptionDetails<crate::public_types::port_ids_ad921bc4de48::T_ClientRemoteObjectHandle>;


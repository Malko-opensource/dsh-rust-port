#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_RuntimeScript {
    identity: std::rc::Rc<()>,
    f_scriptKey: crate::public_types::port_ids_3b62ccdb4536::T_RuntimeScriptKey,
    f_url: crate::wire::WireText,
    f_hash: crate::wire::WireText,
    f_buildId: super::MaybeMissing<crate::wire::WireText>,
    f_sourceMapUrl: super::MaybeMissing<crate::wire::WireText>,
    f_startLine: f64,
    f_startColumn: f64,
    f_endLine: f64,
    f_endColumn: f64,
    f_executionContextId: super::MaybeMissing<f64>,
    f_isModule: super::MaybeMissing<bool>,
    f_length: super::MaybeMissing<f64>,
}
#[derive(Clone)] pub struct T_RuntimeScript(std::rc::Rc<std::cell::RefCell<D_RuntimeScript>>);
impl T_RuntimeScript {
    pub fn new(f_scriptKey: crate::public_types::port_ids_3b62ccdb4536::T_RuntimeScriptKey, f_url: crate::wire::WireText, f_hash: crate::wire::WireText, f_buildId: super::MaybeMissing<crate::wire::WireText>, f_sourceMapUrl: super::MaybeMissing<crate::wire::WireText>, f_startLine: f64, f_startColumn: f64, f_endLine: f64, f_endColumn: f64, f_executionContextId: super::MaybeMissing<f64>, f_isModule: super::MaybeMissing<bool>, f_length: super::MaybeMissing<f64>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_RuntimeScript{identity: std::rc::Rc::new(()), f_scriptKey, f_url, f_hash, f_buildId, f_sourceMapUrl, f_startLine, f_startColumn, f_endLine, f_endColumn, f_executionContextId, f_isModule, f_length})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_scriptKey(&self)->crate::public_types::port_ids_3b62ccdb4536::T_RuntimeScriptKey{self.0.borrow().f_scriptKey.clone()}
    pub fn f_url(&self)->crate::wire::WireText{self.0.borrow().f_url.clone()}
    pub fn f_hash(&self)->crate::wire::WireText{self.0.borrow().f_hash.clone()}
    pub fn f_buildId(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_buildId.clone()}
    pub fn f_sourceMapUrl(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_sourceMapUrl.clone()}
    pub fn f_startLine(&self)->f64{self.0.borrow().f_startLine.clone()}
    pub fn f_startColumn(&self)->f64{self.0.borrow().f_startColumn.clone()}
    pub fn f_endLine(&self)->f64{self.0.borrow().f_endLine.clone()}
    pub fn f_endColumn(&self)->f64{self.0.borrow().f_endColumn.clone()}
    pub fn f_executionContextId(&self)->super::MaybeMissing<f64>{self.0.borrow().f_executionContextId.clone()}
    pub fn f_isModule(&self)->super::MaybeMissing<bool>{self.0.borrow().f_isModule.clone()}
    pub fn f_length(&self)->super::MaybeMissing<f64>{self.0.borrow().f_length.clone()}
}
pub struct F_RuntimeScript {
    f_scriptKey: crate::public_types::port_ids_3b62ccdb4536::T_RuntimeScriptKey,
    f_url: crate::wire::WireText,
    f_hash: crate::wire::WireText,
    f_buildId: super::MaybeMissing<crate::wire::WireText>,
    f_sourceMapUrl: super::MaybeMissing<crate::wire::WireText>,
    f_startLine: f64,
    f_startColumn: f64,
    f_endLine: f64,
    f_endColumn: f64,
    f_executionContextId: super::MaybeMissing<f64>,
    f_isModule: super::MaybeMissing<bool>,
    f_length: super::MaybeMissing<f64>,
}
impl F_RuntimeScript {
    pub fn new(f_scriptKey: crate::public_types::port_ids_3b62ccdb4536::T_RuntimeScriptKey, f_url: crate::wire::WireText, f_hash: crate::wire::WireText, f_buildId: super::MaybeMissing<crate::wire::WireText>, f_sourceMapUrl: super::MaybeMissing<crate::wire::WireText>, f_startLine: f64, f_startColumn: f64, f_endLine: f64, f_endColumn: f64, f_executionContextId: super::MaybeMissing<f64>, f_isModule: super::MaybeMissing<bool>, f_length: super::MaybeMissing<f64>)->Self{Self{f_scriptKey, f_url, f_hash, f_buildId, f_sourceMapUrl, f_startLine, f_startColumn, f_endLine, f_endColumn, f_executionContextId, f_isModule, f_length}}
    pub fn f_scriptKey(&self)->&crate::public_types::port_ids_3b62ccdb4536::T_RuntimeScriptKey{&self.f_scriptKey}
    pub fn f_url(&self)->&crate::wire::WireText{&self.f_url}
    pub fn f_hash(&self)->&crate::wire::WireText{&self.f_hash}
    pub fn f_buildId(&self)->&super::MaybeMissing<crate::wire::WireText>{&self.f_buildId}
    pub fn f_sourceMapUrl(&self)->&super::MaybeMissing<crate::wire::WireText>{&self.f_sourceMapUrl}
    pub fn f_startLine(&self)->&f64{&self.f_startLine}
    pub fn f_startColumn(&self)->&f64{&self.f_startColumn}
    pub fn f_endLine(&self)->&f64{&self.f_endLine}
    pub fn f_endColumn(&self)->&f64{&self.f_endColumn}
    pub fn f_executionContextId(&self)->&super::MaybeMissing<f64>{&self.f_executionContextId}
    pub fn f_isModule(&self)->&super::MaybeMissing<bool>{&self.f_isModule}
    pub fn f_length(&self)->&super::MaybeMissing<f64>{&self.f_length}
}


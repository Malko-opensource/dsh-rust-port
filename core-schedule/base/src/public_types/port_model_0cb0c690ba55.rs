#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_CordisRuntimeSource {
    identity: std::rc::Rc<()>,
    f_sourceId: crate::public_types::port_model_0cb0c690ba55::T_CordisRuntimeSourceId,
    f_kind: crate::contracts::port_model_0cb0c690ba55::T_CordisRuntimeSourceKind,
    f_label: crate::wire::WireText,
}
#[derive(Clone)] pub struct T_CordisRuntimeSource(std::rc::Rc<std::cell::RefCell<D_CordisRuntimeSource>>);
impl T_CordisRuntimeSource {
    pub fn new(f_sourceId: crate::public_types::port_model_0cb0c690ba55::T_CordisRuntimeSourceId, f_kind: crate::contracts::port_model_0cb0c690ba55::T_CordisRuntimeSourceKind, f_label: crate::wire::WireText)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_CordisRuntimeSource{identity: std::rc::Rc::new(()), f_sourceId, f_kind, f_label})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_sourceId(&self)->crate::public_types::port_model_0cb0c690ba55::T_CordisRuntimeSourceId{self.0.borrow().f_sourceId.clone()}
    pub fn f_kind(&self)->crate::contracts::port_model_0cb0c690ba55::T_CordisRuntimeSourceKind{self.0.borrow().f_kind.clone()}
    pub fn f_label(&self)->crate::wire::WireText{self.0.borrow().f_label.clone()}
}
pub struct F_CordisRuntimeSource {
    f_sourceId: crate::public_types::port_model_0cb0c690ba55::T_CordisRuntimeSourceId,
    f_kind: crate::contracts::port_model_0cb0c690ba55::T_CordisRuntimeSourceKind,
    f_label: crate::wire::WireText,
}
impl F_CordisRuntimeSource {
    pub fn new(f_sourceId: crate::public_types::port_model_0cb0c690ba55::T_CordisRuntimeSourceId, f_kind: crate::contracts::port_model_0cb0c690ba55::T_CordisRuntimeSourceKind, f_label: crate::wire::WireText)->Self{Self{f_sourceId, f_kind, f_label}}
    pub fn f_sourceId(&self)->&crate::public_types::port_model_0cb0c690ba55::T_CordisRuntimeSourceId{&self.f_sourceId}
    pub fn f_kind(&self)->&crate::contracts::port_model_0cb0c690ba55::T_CordisRuntimeSourceKind{&self.f_kind}
    pub fn f_label(&self)->&crate::wire::WireText{&self.f_label}
}

pub type T_CordisRuntimeSourceId = crate::brand::BrandedString<super::B_35da73cca0c054a34045c3e84fa5e292f1f741f151c9a444cc0921cf7674d548>;


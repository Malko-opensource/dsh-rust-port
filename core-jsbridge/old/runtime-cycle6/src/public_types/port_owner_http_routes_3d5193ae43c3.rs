#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_OwnerOperation {
    identity: std::rc::Rc<()>,
    f_relay: super::MaybeUndefined<crate::wire::WireText>,
    f_relayRevision: f64,
    f_instanceKey: crate::wire::WireText,
}
#[derive(Clone)] pub struct T_OwnerOperation(std::rc::Rc<std::cell::RefCell<D_OwnerOperation>>);
impl T_OwnerOperation {
    pub fn new(f_relay: super::MaybeUndefined<crate::wire::WireText>, f_relayRevision: f64, f_instanceKey: crate::wire::WireText)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_OwnerOperation{identity: std::rc::Rc::new(()), f_relay, f_relayRevision, f_instanceKey})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_relay(&self)->super::MaybeUndefined<crate::wire::WireText>{self.0.borrow().f_relay.clone()}
    pub fn f_relayRevision(&self)->f64{self.0.borrow().f_relayRevision.clone()}
    pub fn f_instanceKey(&self)->crate::wire::WireText{self.0.borrow().f_instanceKey.clone()}
}
pub struct F_OwnerOperation {
    f_relay: super::MaybeUndefined<crate::wire::WireText>,
    f_relayRevision: f64,
    f_instanceKey: crate::wire::WireText,
}
impl F_OwnerOperation {
    pub fn new(f_relay: super::MaybeUndefined<crate::wire::WireText>, f_relayRevision: f64, f_instanceKey: crate::wire::WireText)->Self{Self{f_relay, f_relayRevision, f_instanceKey}}
    pub fn f_relay(&self)->&super::MaybeUndefined<crate::wire::WireText>{&self.f_relay}
    pub fn f_relayRevision(&self)->&f64{&self.f_relayRevision}
    pub fn f_instanceKey(&self)->&crate::wire::WireText{&self.f_instanceKey}
}


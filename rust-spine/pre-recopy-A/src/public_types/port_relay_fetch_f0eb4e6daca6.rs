#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct B_N_RelayEnvironment_0 {
    identity: std::rc::Rc<()>,
    f_value: crate::wire::WireText,
}
#[derive(Clone)] pub struct N_RelayEnvironment_0(std::rc::Rc<std::cell::RefCell<B_N_RelayEnvironment_0>>);
impl N_RelayEnvironment_0 {
    pub fn new(f_value: crate::wire::WireText)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_RelayEnvironment_0{identity: std::rc::Rc::new(()), f_value})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_value(&self)->crate::wire::WireText{self.0.borrow().f_value.clone()}
}
pub struct Z_N_RelayEnvironment_0 {
    f_value: crate::wire::WireText,
}
impl Z_N_RelayEnvironment_0 {
    pub fn new(f_value: crate::wire::WireText)->Self{Self{f_value}}
    pub fn f_value(&self)->&crate::wire::WireText{&self.f_value}
}

pub type T_RelayEnvironment = super::NativeCallable<super::Unknown, (crate::wire::WireText,), Vec<super::Unknown>, super::MaybeUndefined<crate::public_types::port_relay_fetch_f0eb4e6daca6::N_RelayEnvironment_0>>;


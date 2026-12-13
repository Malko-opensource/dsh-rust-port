#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_NativeProtocolNotification {
    identity: std::rc::Rc<()>,
    f_method: crate::wire::WireText,
    f_params: super::MaybeMissing<super::ReadonlyDictionary<super::Unknown>>,
}
#[derive(Clone)] pub struct T_NativeProtocolNotification(std::rc::Rc<std::cell::RefCell<D_NativeProtocolNotification>>);
impl T_NativeProtocolNotification {
    pub fn new(f_method: crate::wire::WireText, f_params: super::MaybeMissing<super::ReadonlyDictionary<super::Unknown>>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_NativeProtocolNotification{identity: std::rc::Rc::new(()), f_method, f_params})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_method(&self)->crate::wire::WireText{self.0.borrow().f_method.clone()}
    pub fn f_params(&self)->super::MaybeMissing<super::ReadonlyDictionary<super::Unknown>>{self.0.borrow().f_params.clone()}
}

struct B_N_RealmCapability_1<P_0: Clone> {
    identity: std::rc::Rc<()>,
    f_state: crate::public_types::S_91965d4c5f7bdb761a9865c0ede104576d129c661a00774850eb5ee1ec11922f,
    f_backend: P_0,
}
#[derive(Clone)] pub struct N_RealmCapability_1<P_0: Clone>(std::rc::Rc<std::cell::RefCell<B_N_RealmCapability_1<P_0>>>);
impl<P_0: Clone> N_RealmCapability_1<P_0> {
    pub fn new(f_state: crate::public_types::S_91965d4c5f7bdb761a9865c0ede104576d129c661a00774850eb5ee1ec11922f, f_backend: P_0)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_RealmCapability_1{identity: std::rc::Rc::new(()), f_state, f_backend})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_state(&self)->crate::public_types::S_91965d4c5f7bdb761a9865c0ede104576d129c661a00774850eb5ee1ec11922f{self.0.borrow().f_state.clone()}
    pub fn f_backend(&self)->P_0{self.0.borrow().f_backend.clone()}
}

struct B_N_RealmCapability_2 {
    identity: std::rc::Rc<()>,
    f_state: crate::public_types::S_49b82cda5c3c5a2691a3a9691634dc663399ca9cfc8d9f30ade9f7b991bb9de9,
    f_reason: crate::wire::WireText,
}
#[derive(Clone)] pub struct N_RealmCapability_2(std::rc::Rc<std::cell::RefCell<B_N_RealmCapability_2>>);
impl N_RealmCapability_2 {
    pub fn new(f_state: crate::public_types::S_49b82cda5c3c5a2691a3a9691634dc663399ca9cfc8d9f30ade9f7b991bb9de9, f_reason: crate::wire::WireText)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_RealmCapability_2{identity: std::rc::Rc::new(()), f_state, f_reason})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_state(&self)->crate::public_types::S_49b82cda5c3c5a2691a3a9691634dc663399ca9cfc8d9f30ade9f7b991bb9de9{self.0.borrow().f_state.clone()}
    pub fn f_reason(&self)->crate::wire::WireText{self.0.borrow().f_reason.clone()}
}
pub struct Z_N_RealmCapability_2 {
    f_state: crate::public_types::S_49b82cda5c3c5a2691a3a9691634dc663399ca9cfc8d9f30ade9f7b991bb9de9,
    f_reason: crate::wire::WireText,
}
impl Z_N_RealmCapability_2 {
    pub fn new(f_state: crate::public_types::S_49b82cda5c3c5a2691a3a9691634dc663399ca9cfc8d9f30ade9f7b991bb9de9, f_reason: crate::wire::WireText)->Self{Self{f_state, f_reason}}
    pub fn f_state(&self)->&crate::public_types::S_49b82cda5c3c5a2691a3a9691634dc663399ca9cfc8d9f30ade9f7b991bb9de9{&self.f_state}
    pub fn f_reason(&self)->&crate::wire::WireText{&self.f_reason}
}

#[derive(Clone)] pub enum U_RealmCapability_0<P_0: Clone> { V0(crate::public_types::port_realm_c02bdd1ebc97::N_RealmCapability_1<P_0>), V1(crate::public_types::port_realm_c02bdd1ebc97::N_RealmCapability_2) }

pub struct A_RealmCapability<P_0: Clone>(std::marker::PhantomData<fn()->(P_0,)>);
pub trait Y_RealmCapability { type Output; }
impl<P_0: Clone> Y_RealmCapability for A_RealmCapability<P_0> {type Output=crate::public_types::port_realm_c02bdd1ebc97::U_RealmCapability_0<P_0>;}
pub type T_RealmCapability<P_0> = <A_RealmCapability<P_0> as Y_RealmCapability>::Output;


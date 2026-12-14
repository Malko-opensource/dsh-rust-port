#![allow(non_snake_case,non_camel_case_types,dead_code)]

pub use crate::public_types::port_types_d7466113a74f::T_WebProviderInfo as T_WebProviderInfo;

pub use crate::public_types::port_types_d7466113a74f::T_WebProviderList as T_WebProviderList;

struct D_WebRuntimeConfig {
    identity: std::rc::Rc<()>,
    f_searchProvider: super::Reader<super::M_get, super::MaybeUndefined<crate::wire::WireText>>,
    f_fetchProvider: super::Reader<super::M_get, super::MaybeUndefined<crate::wire::WireText>>,
}
#[derive(Clone)] pub struct T_WebRuntimeConfig(std::rc::Rc<std::cell::RefCell<D_WebRuntimeConfig>>);
impl T_WebRuntimeConfig {
    pub fn new(f_searchProvider: super::Reader<super::M_get, super::MaybeUndefined<crate::wire::WireText>>, f_fetchProvider: super::Reader<super::M_get, super::MaybeUndefined<crate::wire::WireText>>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_WebRuntimeConfig{identity: std::rc::Rc::new(()), f_searchProvider, f_fetchProvider})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_searchProvider(&self)->super::Reader<super::M_get, super::MaybeUndefined<crate::wire::WireText>>{self.0.borrow().f_searchProvider.clone()}
    pub fn f_fetchProvider(&self)->super::Reader<super::M_get, super::MaybeUndefined<crate::wire::WireText>>{self.0.borrow().f_fetchProvider.clone()}
}


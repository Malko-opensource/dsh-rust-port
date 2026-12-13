#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_DeepSeekAuthUnresolved {
    identity: std::rc::Rc<()>,
    f_kind: crate::contracts::port_types_fa781a09cfa5::T_DeepSeekAuthKind,
    f_unresolved: crate::public_types::S_0088886e451f496cab59126f8a951a71d6edc5fba5c5cbe2766c1103402a4571,
    f_error: super::Unknown,
}
#[derive(Clone)] pub struct T_DeepSeekAuthUnresolved(std::rc::Rc<std::cell::RefCell<D_DeepSeekAuthUnresolved>>);
impl T_DeepSeekAuthUnresolved {
    pub fn new(f_kind: crate::contracts::port_types_fa781a09cfa5::T_DeepSeekAuthKind, f_unresolved: crate::public_types::S_0088886e451f496cab59126f8a951a71d6edc5fba5c5cbe2766c1103402a4571, f_error: super::Unknown)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_DeepSeekAuthUnresolved{identity: std::rc::Rc::new(()), f_kind, f_unresolved, f_error})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_kind(&self)->crate::contracts::port_types_fa781a09cfa5::T_DeepSeekAuthKind{self.0.borrow().f_kind.clone()}
    pub fn f_unresolved(&self)->crate::public_types::S_0088886e451f496cab59126f8a951a71d6edc5fba5c5cbe2766c1103402a4571{self.0.borrow().f_unresolved.clone()}
    pub fn f_error(&self)->super::Unknown{self.0.borrow().f_error.clone()}
}


#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_RuntimePropertyDescriptor<P_0: super::StringValue> {
    identity: std::rc::Rc<()>,
    f_name: crate::wire::WireText,
    f_value: super::MaybeMissing<crate::public_types::port_remote_object_5310cce89f91::T_RuntimeRemoteObject<P_0>>,
    f_writable: super::MaybeMissing<bool>,
    f_get: super::MaybeMissing<crate::public_types::port_remote_object_5310cce89f91::T_RuntimeRemoteObject<P_0>>,
    f_set: super::MaybeMissing<crate::public_types::port_remote_object_5310cce89f91::T_RuntimeRemoteObject<P_0>>,
    f_configurable: bool,
    f_enumerable: bool,
    f_wasThrown: super::MaybeMissing<bool>,
    f_isOwn: super::MaybeMissing<bool>,
    f_symbol: super::MaybeMissing<crate::public_types::port_remote_object_5310cce89f91::T_RuntimeRemoteObject<P_0>>,
}
#[derive(Clone)] pub struct T_RuntimePropertyDescriptor<P_0: super::StringValue>(std::rc::Rc<std::cell::RefCell<D_RuntimePropertyDescriptor<P_0>>>);
impl<P_0: super::StringValue> T_RuntimePropertyDescriptor<P_0> {
    pub fn new(f_name: crate::wire::WireText, f_value: super::MaybeMissing<crate::public_types::port_remote_object_5310cce89f91::T_RuntimeRemoteObject<P_0>>, f_writable: super::MaybeMissing<bool>, f_get: super::MaybeMissing<crate::public_types::port_remote_object_5310cce89f91::T_RuntimeRemoteObject<P_0>>, f_set: super::MaybeMissing<crate::public_types::port_remote_object_5310cce89f91::T_RuntimeRemoteObject<P_0>>, f_configurable: bool, f_enumerable: bool, f_wasThrown: super::MaybeMissing<bool>, f_isOwn: super::MaybeMissing<bool>, f_symbol: super::MaybeMissing<crate::public_types::port_remote_object_5310cce89f91::T_RuntimeRemoteObject<P_0>>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_RuntimePropertyDescriptor{identity: std::rc::Rc::new(()), f_name, f_value, f_writable, f_get, f_set, f_configurable, f_enumerable, f_wasThrown, f_isOwn, f_symbol})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_name(&self)->crate::wire::WireText{self.0.borrow().f_name.clone()}
    pub fn f_value(&self)->super::MaybeMissing<crate::public_types::port_remote_object_5310cce89f91::T_RuntimeRemoteObject<P_0>>{self.0.borrow().f_value.clone()}
    pub fn f_writable(&self)->super::MaybeMissing<bool>{self.0.borrow().f_writable.clone()}
    pub fn f_get(&self)->super::MaybeMissing<crate::public_types::port_remote_object_5310cce89f91::T_RuntimeRemoteObject<P_0>>{self.0.borrow().f_get.clone()}
    pub fn f_set(&self)->super::MaybeMissing<crate::public_types::port_remote_object_5310cce89f91::T_RuntimeRemoteObject<P_0>>{self.0.borrow().f_set.clone()}
    pub fn f_configurable(&self)->bool{self.0.borrow().f_configurable.clone()}
    pub fn f_enumerable(&self)->bool{self.0.borrow().f_enumerable.clone()}
    pub fn f_wasThrown(&self)->super::MaybeMissing<bool>{self.0.borrow().f_wasThrown.clone()}
    pub fn f_isOwn(&self)->super::MaybeMissing<bool>{self.0.borrow().f_isOwn.clone()}
    pub fn f_symbol(&self)->super::MaybeMissing<crate::public_types::port_remote_object_5310cce89f91::T_RuntimeRemoteObject<P_0>>{self.0.borrow().f_symbol.clone()}
}

pub type G_255d56a3bfb59f82dfcf77d8b691d4aa7c12a77f077fb6880edca2f67ebcb8f1 = crate::public_types::port_property_fee607f1b131::T_RuntimePropertyDescriptor<crate::public_types::port_ids_ad921bc4de48::T_ClientRemoteObjectHandle>;

struct D_RuntimeInternalPropertyDescriptor<P_0: super::StringValue> {
    identity: std::rc::Rc<()>,
    f_name: crate::wire::WireText,
    f_value: super::MaybeMissing<crate::public_types::port_remote_object_5310cce89f91::T_RuntimeRemoteObject<P_0>>,
}
#[derive(Clone)] pub struct T_RuntimeInternalPropertyDescriptor<P_0: super::StringValue>(std::rc::Rc<std::cell::RefCell<D_RuntimeInternalPropertyDescriptor<P_0>>>);
impl<P_0: super::StringValue> T_RuntimeInternalPropertyDescriptor<P_0> {
    pub fn new(f_name: crate::wire::WireText, f_value: super::MaybeMissing<crate::public_types::port_remote_object_5310cce89f91::T_RuntimeRemoteObject<P_0>>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_RuntimeInternalPropertyDescriptor{identity: std::rc::Rc::new(()), f_name, f_value})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_name(&self)->crate::wire::WireText{self.0.borrow().f_name.clone()}
    pub fn f_value(&self)->super::MaybeMissing<crate::public_types::port_remote_object_5310cce89f91::T_RuntimeRemoteObject<P_0>>{self.0.borrow().f_value.clone()}
}

pub type G_b376fa52b13703dc2cf487ed4805f2e9422d262c5dea020b380f8aa48ff6914e = crate::public_types::port_property_fee607f1b131::T_RuntimeInternalPropertyDescriptor<crate::public_types::port_ids_ad921bc4de48::T_ClientRemoteObjectHandle>;

struct D_RuntimePrivatePropertyDescriptor<P_0: super::StringValue> {
    identity: std::rc::Rc<()>,
    f_name: crate::wire::WireText,
    f_value: super::MaybeMissing<crate::public_types::port_remote_object_5310cce89f91::T_RuntimeRemoteObject<P_0>>,
    f_get: super::MaybeMissing<crate::public_types::port_remote_object_5310cce89f91::T_RuntimeRemoteObject<P_0>>,
    f_set: super::MaybeMissing<crate::public_types::port_remote_object_5310cce89f91::T_RuntimeRemoteObject<P_0>>,
}
#[derive(Clone)] pub struct T_RuntimePrivatePropertyDescriptor<P_0: super::StringValue>(std::rc::Rc<std::cell::RefCell<D_RuntimePrivatePropertyDescriptor<P_0>>>);
impl<P_0: super::StringValue> T_RuntimePrivatePropertyDescriptor<P_0> {
    pub fn new(f_name: crate::wire::WireText, f_value: super::MaybeMissing<crate::public_types::port_remote_object_5310cce89f91::T_RuntimeRemoteObject<P_0>>, f_get: super::MaybeMissing<crate::public_types::port_remote_object_5310cce89f91::T_RuntimeRemoteObject<P_0>>, f_set: super::MaybeMissing<crate::public_types::port_remote_object_5310cce89f91::T_RuntimeRemoteObject<P_0>>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_RuntimePrivatePropertyDescriptor{identity: std::rc::Rc::new(()), f_name, f_value, f_get, f_set})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_name(&self)->crate::wire::WireText{self.0.borrow().f_name.clone()}
    pub fn f_value(&self)->super::MaybeMissing<crate::public_types::port_remote_object_5310cce89f91::T_RuntimeRemoteObject<P_0>>{self.0.borrow().f_value.clone()}
    pub fn f_get(&self)->super::MaybeMissing<crate::public_types::port_remote_object_5310cce89f91::T_RuntimeRemoteObject<P_0>>{self.0.borrow().f_get.clone()}
    pub fn f_set(&self)->super::MaybeMissing<crate::public_types::port_remote_object_5310cce89f91::T_RuntimeRemoteObject<P_0>>{self.0.borrow().f_set.clone()}
}


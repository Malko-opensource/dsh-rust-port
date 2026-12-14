#![allow(non_snake_case,non_camel_case_types,dead_code)]

pub type T_AlsSnapshot = super::Unknown;

struct D_AlsToken {
    identity: std::rc::Rc<()>,
    f_ok: bool,
    f_value: super::MaybeMissing<super::Unknown>,
    f_error: super::MaybeMissing<super::Unknown>,
    f_snapshot: crate::public_types::port_als_runtime_87759757307a::T_AlsSnapshot,
}
#[derive(Clone)] pub struct T_AlsToken(std::rc::Rc<std::cell::RefCell<D_AlsToken>>);
impl T_AlsToken {
    pub fn new(f_ok: bool, f_value: super::MaybeMissing<super::Unknown>, f_error: super::MaybeMissing<super::Unknown>, f_snapshot: crate::public_types::port_als_runtime_87759757307a::T_AlsSnapshot)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_AlsToken{identity: std::rc::Rc::new(()), f_ok, f_value, f_error, f_snapshot})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_ok(&self)->bool{self.0.borrow().f_ok.clone()}
    pub fn f_value(&self)->super::MaybeMissing<super::Unknown>{self.0.borrow().f_value.clone()}
    pub fn f_error(&self)->super::MaybeMissing<super::Unknown>{self.0.borrow().f_error.clone()}
    pub fn f_snapshot(&self)->crate::public_types::port_als_runtime_87759757307a::T_AlsSnapshot{self.0.borrow().f_snapshot.clone()}
}


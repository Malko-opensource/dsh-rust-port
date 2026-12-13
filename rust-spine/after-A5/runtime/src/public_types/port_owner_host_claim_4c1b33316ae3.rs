#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_OwnerHostClaimOptions {
    identity: std::rc::Rc<()>,
    f_alive: super::MaybeMissing<super::NativeCallable<super::Unknown, (f64,), Vec<super::Unknown>, bool>>,
}
#[derive(Clone)] pub struct T_OwnerHostClaimOptions(std::rc::Rc<std::cell::RefCell<D_OwnerHostClaimOptions>>);
impl T_OwnerHostClaimOptions {
    pub fn new(f_alive: super::MaybeMissing<super::NativeCallable<super::Unknown, (f64,), Vec<super::Unknown>, bool>>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_OwnerHostClaimOptions{identity: std::rc::Rc::new(()), f_alive})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_alive(&self)->super::MaybeMissing<super::NativeCallable<super::Unknown, (f64,), Vec<super::Unknown>, bool>>{self.0.borrow().f_alive.clone()}
}


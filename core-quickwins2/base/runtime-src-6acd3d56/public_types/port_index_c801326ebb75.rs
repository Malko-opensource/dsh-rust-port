#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_RetryInternals {
    identity: std::rc::Rc<()>,
    f_random: super::MaybeMissing<super::NativeCallable<super::Unknown, (), Vec<super::Unknown>, f64>>,
}
#[derive(Clone)] pub struct T_RetryInternals(std::rc::Rc<std::cell::RefCell<D_RetryInternals>>);
impl T_RetryInternals {
    pub fn new(f_random: super::MaybeMissing<super::NativeCallable<super::Unknown, (), Vec<super::Unknown>, f64>>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_RetryInternals{identity: std::rc::Rc::new(()), f_random})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_random(&self)->super::MaybeMissing<super::NativeCallable<super::Unknown, (), Vec<super::Unknown>, f64>>{self.0.borrow().f_random.clone()}
    pub fn set_f_random(&self,value:super::MaybeMissing<super::NativeCallable<super::Unknown, (), Vec<super::Unknown>, f64>>){self.0.borrow_mut().f_random=value;}
}


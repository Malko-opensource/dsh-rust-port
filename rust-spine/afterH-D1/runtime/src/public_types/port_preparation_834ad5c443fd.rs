#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_SessionPreparationOptions {
    identity: std::rc::Rc<()>,
    f_release: super::MaybeMissing<super::NativeCallable<super::Unknown, (), Vec<super::Unknown>, super::IgnoredReturn>>,
}
#[derive(Clone)] pub struct T_SessionPreparationOptions(std::rc::Rc<std::cell::RefCell<D_SessionPreparationOptions>>);
impl T_SessionPreparationOptions {
    pub fn new(f_release: super::MaybeMissing<super::NativeCallable<super::Unknown, (), Vec<super::Unknown>, super::IgnoredReturn>>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_SessionPreparationOptions{identity: std::rc::Rc::new(()), f_release})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_release(&self)->super::MaybeMissing<super::NativeCallable<super::Unknown, (), Vec<super::Unknown>, super::IgnoredReturn>>{self.0.borrow().f_release.clone()}
}


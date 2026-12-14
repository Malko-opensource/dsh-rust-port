#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_Config {
    identity: std::rc::Rc<()>,
    f_readSecret: super::NativeCallable<super::Unknown, (), Vec<super::Unknown>, crate::wire::WireText>,
}
#[derive(Clone)] pub struct T_Config(std::rc::Rc<std::cell::RefCell<D_Config>>);
impl T_Config {
    pub fn new(f_readSecret: super::NativeCallable<super::Unknown, (), Vec<super::Unknown>, crate::wire::WireText>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_Config{identity: std::rc::Rc::new(()), f_readSecret})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_readSecret(&self)->super::NativeCallable<super::Unknown, (), Vec<super::Unknown>, crate::wire::WireText>{self.0.borrow().f_readSecret.clone()}
    pub fn set_f_readSecret(&self,value:super::NativeCallable<super::Unknown, (), Vec<super::Unknown>, crate::wire::WireText>){self.0.borrow_mut().f_readSecret=value;}
}


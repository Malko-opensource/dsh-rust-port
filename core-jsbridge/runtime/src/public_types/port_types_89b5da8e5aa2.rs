#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_ModelsConfig {
    identity: std::rc::Rc<()>,
    f_credentialOnboarding: super::Reader<super::M_get, bool>,
}
#[derive(Clone)] pub struct T_ModelsConfig(std::rc::Rc<std::cell::RefCell<D_ModelsConfig>>);
impl T_ModelsConfig {
    pub fn new(f_credentialOnboarding: super::Reader<super::M_get, bool>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_ModelsConfig{identity: std::rc::Rc::new(()), f_credentialOnboarding})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_credentialOnboarding(&self)->super::Reader<super::M_get, bool>{self.0.borrow().f_credentialOnboarding.clone()}
    pub fn set_f_credentialOnboarding(&self,value:super::Reader<super::M_get, bool>){self.0.borrow_mut().f_credentialOnboarding=value;}
}


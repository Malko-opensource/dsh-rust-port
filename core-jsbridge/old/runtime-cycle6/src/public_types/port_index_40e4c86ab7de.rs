#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_Config {
    identity: std::rc::Rc<()>,
    f_provider: super::Reader<super::M_get, crate::contracts::port_types_1d894d2f058b::T_TranslationProvider>,
    f_targetLanguage: super::Reader<super::M_get, crate::wire::WireText>,
}
#[derive(Clone)] pub struct T_Config(std::rc::Rc<std::cell::RefCell<D_Config>>);
impl T_Config {
    pub fn new(f_provider: super::Reader<super::M_get, crate::contracts::port_types_1d894d2f058b::T_TranslationProvider>, f_targetLanguage: super::Reader<super::M_get, crate::wire::WireText>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_Config{identity: std::rc::Rc::new(()), f_provider, f_targetLanguage})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_provider(&self)->super::Reader<super::M_get, crate::contracts::port_types_1d894d2f058b::T_TranslationProvider>{self.0.borrow().f_provider.clone()}
    pub fn set_f_provider(&self,value:super::Reader<super::M_get, crate::contracts::port_types_1d894d2f058b::T_TranslationProvider>){self.0.borrow_mut().f_provider=value;}
    pub fn f_targetLanguage(&self)->super::Reader<super::M_get, crate::wire::WireText>{self.0.borrow().f_targetLanguage.clone()}
    pub fn set_f_targetLanguage(&self,value:super::Reader<super::M_get, crate::wire::WireText>){self.0.borrow_mut().f_targetLanguage=value;}
}


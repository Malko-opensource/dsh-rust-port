#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_Config {
    identity: std::rc::Rc<()>,
    f_apiKey: super::Reader<super::M_get, super::MaybeUndefined<crate::wire::WireText>>,
    f_apiKeyEnv: super::Reader<super::M_get, crate::wire::WireText>,
    f_baseURL: super::Reader<super::M_get, super::MaybeUndefined<crate::wire::WireText>>,
    f_model: super::Reader<super::M_get, crate::wire::WireText>,
    f_apiVersion: super::Reader<super::M_get, crate::wire::WireText>,
    f_maxTokens: super::Reader<super::M_get, f64>,
    f_maxUses: super::Reader<super::M_get, f64>,
}
#[derive(Clone)] pub struct T_Config(std::rc::Rc<std::cell::RefCell<D_Config>>);
impl T_Config {
    pub fn new(f_apiKey: super::Reader<super::M_get, super::MaybeUndefined<crate::wire::WireText>>, f_apiKeyEnv: super::Reader<super::M_get, crate::wire::WireText>, f_baseURL: super::Reader<super::M_get, super::MaybeUndefined<crate::wire::WireText>>, f_model: super::Reader<super::M_get, crate::wire::WireText>, f_apiVersion: super::Reader<super::M_get, crate::wire::WireText>, f_maxTokens: super::Reader<super::M_get, f64>, f_maxUses: super::Reader<super::M_get, f64>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_Config{identity: std::rc::Rc::new(()), f_apiKey, f_apiKeyEnv, f_baseURL, f_model, f_apiVersion, f_maxTokens, f_maxUses})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_apiKey(&self)->super::Reader<super::M_get, super::MaybeUndefined<crate::wire::WireText>>{self.0.borrow().f_apiKey.clone()}
    pub fn set_f_apiKey(&self,value:super::Reader<super::M_get, super::MaybeUndefined<crate::wire::WireText>>){self.0.borrow_mut().f_apiKey=value;}
    pub fn f_apiKeyEnv(&self)->super::Reader<super::M_get, crate::wire::WireText>{self.0.borrow().f_apiKeyEnv.clone()}
    pub fn set_f_apiKeyEnv(&self,value:super::Reader<super::M_get, crate::wire::WireText>){self.0.borrow_mut().f_apiKeyEnv=value;}
    pub fn f_baseURL(&self)->super::Reader<super::M_get, super::MaybeUndefined<crate::wire::WireText>>{self.0.borrow().f_baseURL.clone()}
    pub fn set_f_baseURL(&self,value:super::Reader<super::M_get, super::MaybeUndefined<crate::wire::WireText>>){self.0.borrow_mut().f_baseURL=value;}
    pub fn f_model(&self)->super::Reader<super::M_get, crate::wire::WireText>{self.0.borrow().f_model.clone()}
    pub fn set_f_model(&self,value:super::Reader<super::M_get, crate::wire::WireText>){self.0.borrow_mut().f_model=value;}
    pub fn f_apiVersion(&self)->super::Reader<super::M_get, crate::wire::WireText>{self.0.borrow().f_apiVersion.clone()}
    pub fn set_f_apiVersion(&self,value:super::Reader<super::M_get, crate::wire::WireText>){self.0.borrow_mut().f_apiVersion=value;}
    pub fn f_maxTokens(&self)->super::Reader<super::M_get, f64>{self.0.borrow().f_maxTokens.clone()}
    pub fn set_f_maxTokens(&self,value:super::Reader<super::M_get, f64>){self.0.borrow_mut().f_maxTokens=value;}
    pub fn f_maxUses(&self)->super::Reader<super::M_get, f64>{self.0.borrow().f_maxUses.clone()}
    pub fn set_f_maxUses(&self,value:super::Reader<super::M_get, f64>){self.0.borrow_mut().f_maxUses=value;}
}


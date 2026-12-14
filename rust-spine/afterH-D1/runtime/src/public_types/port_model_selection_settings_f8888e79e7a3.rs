#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_Config {
    identity: std::rc::Rc<()>,
    f_enabled: super::Reader<super::M_get, bool>,
    f_allowedModels: super::Reader<super::M_get, super::FrozenArray<super::Snapshot<crate::public_types::port_model_selection_34b465487ef7::F_AllowedModelRoute>>>,
    f_defaultModel: super::Reader<super::M_get, super::MaybeUndefined<super::Snapshot<crate::public_types::port_model_selection_34b465487ef7::F_AllowedModelRoute>>>,
}
#[derive(Clone)] pub struct T_Config(std::rc::Rc<std::cell::RefCell<D_Config>>);
impl T_Config {
    pub fn new(f_enabled: super::Reader<super::M_get, bool>, f_allowedModels: super::Reader<super::M_get, super::FrozenArray<super::Snapshot<crate::public_types::port_model_selection_34b465487ef7::F_AllowedModelRoute>>>, f_defaultModel: super::Reader<super::M_get, super::MaybeUndefined<super::Snapshot<crate::public_types::port_model_selection_34b465487ef7::F_AllowedModelRoute>>>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_Config{identity: std::rc::Rc::new(()), f_enabled, f_allowedModels, f_defaultModel})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_enabled(&self)->super::Reader<super::M_get, bool>{self.0.borrow().f_enabled.clone()}
    pub fn set_f_enabled(&self,value:super::Reader<super::M_get, bool>){self.0.borrow_mut().f_enabled=value;}
    pub fn f_allowedModels(&self)->super::Reader<super::M_get, super::FrozenArray<super::Snapshot<crate::public_types::port_model_selection_34b465487ef7::F_AllowedModelRoute>>>{self.0.borrow().f_allowedModels.clone()}
    pub fn set_f_allowedModels(&self,value:super::Reader<super::M_get, super::FrozenArray<super::Snapshot<crate::public_types::port_model_selection_34b465487ef7::F_AllowedModelRoute>>>){self.0.borrow_mut().f_allowedModels=value;}
    pub fn f_defaultModel(&self)->super::Reader<super::M_get, super::MaybeUndefined<super::Snapshot<crate::public_types::port_model_selection_34b465487ef7::F_AllowedModelRoute>>>{self.0.borrow().f_defaultModel.clone()}
    pub fn set_f_defaultModel(&self,value:super::Reader<super::M_get, super::MaybeUndefined<super::Snapshot<crate::public_types::port_model_selection_34b465487ef7::F_AllowedModelRoute>>>){self.0.borrow_mut().f_defaultModel=value;}
}


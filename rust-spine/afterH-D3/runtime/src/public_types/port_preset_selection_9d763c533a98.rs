#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_PresetSelectionRequest {
    identity: std::rc::Rc<()>,
    f_agent_preset: super::MaybeMissing<super::Unknown>,
}
#[derive(Clone)] pub struct T_PresetSelectionRequest(std::rc::Rc<std::cell::RefCell<D_PresetSelectionRequest>>);
impl T_PresetSelectionRequest {
    pub fn new(f_agent_preset: super::MaybeMissing<super::Unknown>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_PresetSelectionRequest{identity: std::rc::Rc::new(()), f_agent_preset})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_agent_preset(&self)->super::MaybeMissing<super::Unknown>{self.0.borrow().f_agent_preset.clone()}
}


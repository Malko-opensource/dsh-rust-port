#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_Config {
    identity: std::rc::Rc<()>,
    f_default: super::MaybeMissing<crate::wire::WireText>,
    f_selectedDefault: super::Reader<super::M_get, super::MaybeUndefined<crate::wire::WireText>>,
}
#[derive(Clone)] pub struct T_Config(std::rc::Rc<std::cell::RefCell<D_Config>>);
impl T_Config {
    pub fn new(f_default: super::MaybeMissing<crate::wire::WireText>, f_selectedDefault: super::Reader<super::M_get, super::MaybeUndefined<crate::wire::WireText>>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_Config{identity: std::rc::Rc::new(()), f_default, f_selectedDefault})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_default(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_default.clone()}
    pub fn set_f_default(&self,value:super::MaybeMissing<crate::wire::WireText>){self.0.borrow_mut().f_default=value;}
    pub fn f_selectedDefault(&self)->super::Reader<super::M_get, super::MaybeUndefined<crate::wire::WireText>>{self.0.borrow().f_selectedDefault.clone()}
    pub fn set_f_selectedDefault(&self,value:super::Reader<super::M_get, super::MaybeUndefined<crate::wire::WireText>>){self.0.borrow_mut().f_selectedDefault=value;}
}

struct D_AgentPreset {
    identity: std::rc::Rc<()>,
    f_id: crate::wire::WireText,
    f_name: super::MaybeMissing<crate::wire::WireText>,
    f_description: super::MaybeMissing<crate::wire::WireText>,
    f_order: super::MaybeMissing<f64>,
    f_broken: super::MaybeMissing<crate::wire::WireText>,
}
#[derive(Clone)] pub struct T_AgentPreset(std::rc::Rc<std::cell::RefCell<D_AgentPreset>>);
impl T_AgentPreset {
    pub fn new(f_id: crate::wire::WireText, f_name: super::MaybeMissing<crate::wire::WireText>, f_description: super::MaybeMissing<crate::wire::WireText>, f_order: super::MaybeMissing<f64>, f_broken: super::MaybeMissing<crate::wire::WireText>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_AgentPreset{identity: std::rc::Rc::new(()), f_id, f_name, f_description, f_order, f_broken})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_id(&self)->crate::wire::WireText{self.0.borrow().f_id.clone()}
    pub fn f_name(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_name.clone()}
    pub fn f_description(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_description.clone()}
    pub fn f_order(&self)->super::MaybeMissing<f64>{self.0.borrow().f_order.clone()}
    pub fn f_broken(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_broken.clone()}
}
pub struct F_AgentPreset {
    f_id: crate::wire::WireText,
    f_name: super::MaybeMissing<crate::wire::WireText>,
    f_description: super::MaybeMissing<crate::wire::WireText>,
    f_order: super::MaybeMissing<f64>,
    f_broken: super::MaybeMissing<crate::wire::WireText>,
}
impl F_AgentPreset {
    pub fn new(f_id: crate::wire::WireText, f_name: super::MaybeMissing<crate::wire::WireText>, f_description: super::MaybeMissing<crate::wire::WireText>, f_order: super::MaybeMissing<f64>, f_broken: super::MaybeMissing<crate::wire::WireText>)->Self{Self{f_id, f_name, f_description, f_order, f_broken}}
    pub fn f_id(&self)->&crate::wire::WireText{&self.f_id}
    pub fn f_name(&self)->&super::MaybeMissing<crate::wire::WireText>{&self.f_name}
    pub fn f_description(&self)->&super::MaybeMissing<crate::wire::WireText>{&self.f_description}
    pub fn f_order(&self)->&super::MaybeMissing<f64>{&self.f_order}
    pub fn f_broken(&self)->&super::MaybeMissing<crate::wire::WireText>{&self.f_broken}
}


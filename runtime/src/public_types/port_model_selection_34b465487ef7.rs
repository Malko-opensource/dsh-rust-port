#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_AllowedModelRoute {
    identity: std::rc::Rc<()>,
    f_provider: crate::wire::WireText,
    f_model: crate::wire::WireText,
}
#[derive(Clone)] pub struct T_AllowedModelRoute(std::rc::Rc<std::cell::RefCell<D_AllowedModelRoute>>);
impl T_AllowedModelRoute {
    pub fn new(f_provider: crate::wire::WireText, f_model: crate::wire::WireText)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_AllowedModelRoute{identity: std::rc::Rc::new(()), f_provider, f_model})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_provider(&self)->crate::wire::WireText{self.0.borrow().f_provider.clone()}
    pub fn f_model(&self)->crate::wire::WireText{self.0.borrow().f_model.clone()}
}
pub struct F_AllowedModelRoute {
    f_provider: crate::wire::WireText,
    f_model: crate::wire::WireText,
}
impl F_AllowedModelRoute {
    pub fn new(f_provider: crate::wire::WireText, f_model: crate::wire::WireText)->Self{Self{f_provider, f_model}}
    pub fn f_provider(&self)->&crate::wire::WireText{&self.f_provider}
    pub fn f_model(&self)->&crate::wire::WireText{&self.f_model}
}


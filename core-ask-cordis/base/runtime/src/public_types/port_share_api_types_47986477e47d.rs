#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_ViewerPluginPolicy {
    identity: std::rc::Rc<()>,
    f_plugin: crate::wire::WireText,
    f_mode: crate::public_types::S_e2a3cb1755990644f65ca31732966444a93078caedc02889dc229f169ef45a70,
    f_endpoints: super::MaybeMissing<super::ReadonlyArray<crate::wire::WireText>>,
}
#[derive(Clone)] pub struct T_ViewerPluginPolicy(std::rc::Rc<std::cell::RefCell<D_ViewerPluginPolicy>>);
impl T_ViewerPluginPolicy {
    pub fn new(f_plugin: crate::wire::WireText, f_mode: crate::public_types::S_e2a3cb1755990644f65ca31732966444a93078caedc02889dc229f169ef45a70, f_endpoints: super::MaybeMissing<super::ReadonlyArray<crate::wire::WireText>>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_ViewerPluginPolicy{identity: std::rc::Rc::new(()), f_plugin, f_mode, f_endpoints})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_plugin(&self)->crate::wire::WireText{self.0.borrow().f_plugin.clone()}
    pub fn f_mode(&self)->crate::public_types::S_e2a3cb1755990644f65ca31732966444a93078caedc02889dc229f169ef45a70{self.0.borrow().f_mode.clone()}
    pub fn f_endpoints(&self)->super::MaybeMissing<super::ReadonlyArray<crate::wire::WireText>>{self.0.borrow().f_endpoints.clone()}
}
pub struct F_ViewerPluginPolicy {
    f_plugin: crate::wire::WireText,
    f_mode: crate::public_types::S_e2a3cb1755990644f65ca31732966444a93078caedc02889dc229f169ef45a70,
    f_endpoints: super::MaybeMissing<super::FrozenArray<crate::wire::WireText>>,
}
impl F_ViewerPluginPolicy {
    pub fn new(f_plugin: crate::wire::WireText, f_mode: crate::public_types::S_e2a3cb1755990644f65ca31732966444a93078caedc02889dc229f169ef45a70, f_endpoints: super::MaybeMissing<super::FrozenArray<crate::wire::WireText>>)->Self{Self{f_plugin, f_mode, f_endpoints}}
    pub fn f_plugin(&self)->&crate::wire::WireText{&self.f_plugin}
    pub fn f_mode(&self)->&crate::public_types::S_e2a3cb1755990644f65ca31732966444a93078caedc02889dc229f169ef45a70{&self.f_mode}
    pub fn f_endpoints(&self)->&super::MaybeMissing<super::FrozenArray<crate::wire::WireText>>{&self.f_endpoints}
}


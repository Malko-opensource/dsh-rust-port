#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_LoadedMod {
    identity: std::rc::Rc<()>,
    f_name: crate::wire::WireText,
    f_version: super::MaybeUndefined<crate::wire::WireText>,
    f_root: crate::wire::WireText,
    f_options: crate::public_types::port_types_60e57921adb1::T_PluginOptions,
    f_order: f64,
}
#[derive(Clone)] pub struct T_LoadedMod(std::rc::Rc<std::cell::RefCell<D_LoadedMod>>);
impl T_LoadedMod {
    pub fn new(f_name: crate::wire::WireText, f_version: super::MaybeUndefined<crate::wire::WireText>, f_root: crate::wire::WireText, f_options: crate::public_types::port_types_60e57921adb1::T_PluginOptions, f_order: f64)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_LoadedMod{identity: std::rc::Rc::new(()), f_name, f_version, f_root, f_options, f_order})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_name(&self)->crate::wire::WireText{self.0.borrow().f_name.clone()}
    pub fn f_version(&self)->super::MaybeUndefined<crate::wire::WireText>{self.0.borrow().f_version.clone()}
    pub fn f_root(&self)->crate::wire::WireText{self.0.borrow().f_root.clone()}
    pub fn f_options(&self)->crate::public_types::port_types_60e57921adb1::T_PluginOptions{self.0.borrow().f_options.clone()}
    pub fn f_order(&self)->f64{self.0.borrow().f_order.clone()}
}


#![allow(non_snake_case,non_camel_case_types,dead_code)]

pub type T_TypertRegistryListener = super::NativeCallable<super::Unknown, (crate::public_types::port_types_985b0253175b::T_TypertRegistryChange,), Vec<super::Unknown>, super::IgnoredReturn>;

struct D_TypertRegistryChange {
    identity: std::rc::Rc<()>,
    f_kind: crate::public_types::S_251e522e8632403865df012a23c334215d0509644ee370ec8e1f56e1041bdf5c,
    f_key: crate::wire::WireText,
}
#[derive(Clone)] pub struct T_TypertRegistryChange(std::rc::Rc<std::cell::RefCell<D_TypertRegistryChange>>);
impl T_TypertRegistryChange {
    pub fn new(f_kind: crate::public_types::S_251e522e8632403865df012a23c334215d0509644ee370ec8e1f56e1041bdf5c, f_key: crate::wire::WireText)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_TypertRegistryChange{identity: std::rc::Rc::new(()), f_kind, f_key})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_kind(&self)->crate::public_types::S_251e522e8632403865df012a23c334215d0509644ee370ec8e1f56e1041bdf5c{self.0.borrow().f_kind.clone()}
    pub fn f_key(&self)->crate::wire::WireText{self.0.borrow().f_key.clone()}
}
pub struct F_TypertRegistryChange {
    f_kind: crate::public_types::S_251e522e8632403865df012a23c334215d0509644ee370ec8e1f56e1041bdf5c,
    f_key: crate::wire::WireText,
}
impl F_TypertRegistryChange {
    pub fn new(f_kind: crate::public_types::S_251e522e8632403865df012a23c334215d0509644ee370ec8e1f56e1041bdf5c, f_key: crate::wire::WireText)->Self{Self{f_kind, f_key}}
    pub fn f_kind(&self)->&crate::public_types::S_251e522e8632403865df012a23c334215d0509644ee370ec8e1f56e1041bdf5c{&self.f_kind}
    pub fn f_key(&self)->&crate::wire::WireText{&self.f_key}
}


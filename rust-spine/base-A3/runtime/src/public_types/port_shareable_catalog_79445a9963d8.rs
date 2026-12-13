#![allow(non_snake_case,non_camel_case_types,dead_code)]

pub type T_PluginMetadataReader = super::NativeCallable<super::Unknown, (crate::wire::WireText,), Vec<super::Unknown>, crate::public_types::port_shareable_catalog_79445a9963d8::T_PluginMetadata>;

struct D_PluginMetadata {
    identity: std::rc::Rc<()>,
    f_package: super::MaybeMissing<crate::wire::WireText>,
    f_titles: super::MaybeMissing<super::ReadonlyDictionary<crate::wire::WireText>>,
    f_bundle: super::MaybeMissing<crate::wire::WireText>,
    f_core: super::MaybeMissing<bool>,
}
#[derive(Clone)] pub struct T_PluginMetadata(std::rc::Rc<std::cell::RefCell<D_PluginMetadata>>);
impl T_PluginMetadata {
    pub fn new(f_package: super::MaybeMissing<crate::wire::WireText>, f_titles: super::MaybeMissing<super::ReadonlyDictionary<crate::wire::WireText>>, f_bundle: super::MaybeMissing<crate::wire::WireText>, f_core: super::MaybeMissing<bool>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_PluginMetadata{identity: std::rc::Rc::new(()), f_package, f_titles, f_bundle, f_core})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_package(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_package.clone()}
    pub fn f_titles(&self)->super::MaybeMissing<super::ReadonlyDictionary<crate::wire::WireText>>{self.0.borrow().f_titles.clone()}
    pub fn f_bundle(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_bundle.clone()}
    pub fn f_core(&self)->super::MaybeMissing<bool>{self.0.borrow().f_core.clone()}
}


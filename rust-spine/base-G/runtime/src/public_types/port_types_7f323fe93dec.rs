#![allow(non_snake_case,non_camel_case_types,dead_code)]

#[derive(Clone)] pub struct Q_LocalizedText_1(super::ReadonlyDictionary<crate::wire::WireText>);
impl Q_LocalizedText_1 {
    pub fn try_from_dictionary(d:&super::ReadonlyDictionary<crate::wire::WireText>)->Option<Self>{(matches!(d.get_own(&[101,110]),super::MaybeMissing::Present(_))).then(||Self(d.clone()))}
    pub fn dictionary(&self)->super::ReadonlyDictionary<crate::wire::WireText>{self.0.clone()}
    pub fn get_own(&self,key:&[u16])->super::MaybeMissing<crate::wire::WireText>{self.0.get_own(key)}
    pub fn same_object(&self,other:&Self)->bool{self.0.same_object(&other.0)}
}

#[derive(Clone)] pub enum U_LocalizedText_0 { V0(crate::wire::WireText), V1(crate::public_types::port_types_7f323fe93dec::Q_LocalizedText_1) }

pub type T_LocalizedText = crate::public_types::port_types_7f323fe93dec::U_LocalizedText_0;

struct D_PluginLocalizedMeta {
    identity: std::rc::Rc<()>,
    f_title: super::MaybeMissing<crate::public_types::port_types_7f323fe93dec::T_LocalizedText>,
    f_description: super::MaybeMissing<crate::public_types::port_types_7f323fe93dec::T_LocalizedText>,
    f_icon: super::MaybeMissing<crate::wire::WireText>,
    f_error: super::MaybeMissing<crate::wire::WireText>,
}
#[derive(Clone)] pub struct T_PluginLocalizedMeta(std::rc::Rc<std::cell::RefCell<D_PluginLocalizedMeta>>);
impl T_PluginLocalizedMeta {
    pub fn new(f_title: super::MaybeMissing<crate::public_types::port_types_7f323fe93dec::T_LocalizedText>, f_description: super::MaybeMissing<crate::public_types::port_types_7f323fe93dec::T_LocalizedText>, f_icon: super::MaybeMissing<crate::wire::WireText>, f_error: super::MaybeMissing<crate::wire::WireText>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_PluginLocalizedMeta{identity: std::rc::Rc::new(()), f_title, f_description, f_icon, f_error})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_title(&self)->super::MaybeMissing<crate::public_types::port_types_7f323fe93dec::T_LocalizedText>{self.0.borrow().f_title.clone()}
    pub fn f_description(&self)->super::MaybeMissing<crate::public_types::port_types_7f323fe93dec::T_LocalizedText>{self.0.borrow().f_description.clone()}
    pub fn f_icon(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_icon.clone()}
    pub fn f_error(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_error.clone()}
}


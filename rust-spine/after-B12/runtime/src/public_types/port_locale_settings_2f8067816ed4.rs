#![allow(non_snake_case,non_camel_case_types,dead_code)]

pub type T_BuiltInLocaleId = crate::public_types::S_46bd23d9c8fbf8c0cdc582cc5ae3fe8454d17dd72d86400de04f81b949f2ee03;

pub type T_LocaleId = crate::wire::WireText;

struct D_LocaleSettings {
    identity: std::rc::Rc<()>,
    f_preference: super::MaybeMissing<crate::public_types::port_locale_settings_2f8067816ed4::T_LocaleId>,
}
#[derive(Clone)] pub struct T_LocaleSettings(std::rc::Rc<std::cell::RefCell<D_LocaleSettings>>);
impl T_LocaleSettings {
    pub fn new(f_preference: super::MaybeMissing<crate::public_types::port_locale_settings_2f8067816ed4::T_LocaleId>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_LocaleSettings{identity: std::rc::Rc::new(()), f_preference})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_preference(&self)->super::MaybeMissing<crate::public_types::port_locale_settings_2f8067816ed4::T_LocaleId>{self.0.borrow().f_preference.clone()}
    pub fn set_f_preference(&self,value:super::MaybeMissing<crate::public_types::port_locale_settings_2f8067816ed4::T_LocaleId>){self.0.borrow_mut().f_preference=value;}
}
pub struct F_LocaleSettings {
    f_preference: super::MaybeMissing<crate::public_types::port_locale_settings_2f8067816ed4::T_LocaleId>,
}
impl F_LocaleSettings {
    pub fn new(f_preference: super::MaybeMissing<crate::public_types::port_locale_settings_2f8067816ed4::T_LocaleId>)->Self{Self{f_preference}}
    pub fn f_preference(&self)->&super::MaybeMissing<crate::public_types::port_locale_settings_2f8067816ed4::T_LocaleId>{&self.f_preference}
}


#![allow(non_snake_case,non_camel_case_types,dead_code)]

pub use crate::public_types::port_locale_settings_2f8067816ed4::T_BuiltInLocaleId as T_BuiltInLocaleId;

pub use crate::public_types::port_locale_settings_2f8067816ed4::T_LocaleId as T_LocaleId;

pub use crate::public_types::port_locale_settings_2f8067816ed4::T_LocaleSettings as T_LocaleSettings;

struct D_Config {
    identity: std::rc::Rc<()>,
    f_preference: super::Reader<super::M_get, super::MaybeUndefined<crate::wire::WireText>>,
}
#[derive(Clone)] pub struct T_Config(std::rc::Rc<std::cell::RefCell<D_Config>>);
impl T_Config {
    pub fn new(f_preference: super::Reader<super::M_get, super::MaybeUndefined<crate::wire::WireText>>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_Config{identity: std::rc::Rc::new(()), f_preference})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_preference(&self)->super::Reader<super::M_get, super::MaybeUndefined<crate::wire::WireText>>{self.0.borrow().f_preference.clone()}
    pub fn set_f_preference(&self,value:super::Reader<super::M_get, super::MaybeUndefined<crate::wire::WireText>>){self.0.borrow_mut().f_preference=value;}
}


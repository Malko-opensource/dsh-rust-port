#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_MarketIndexSummary {
    identity: std::rc::Rc<()>,
    f_url: crate::wire::WireText,
    f_title: super::MaybeMissing<crate::public_types::port_types_7f323fe93dec::T_LocalizedText>,
    f_description: super::MaybeMissing<crate::public_types::port_types_7f323fe93dec::T_LocalizedText>,
    f_error: super::MaybeMissing<crate::wire::WireText>,
}
#[derive(Clone)] pub struct T_MarketIndexSummary(std::rc::Rc<std::cell::RefCell<D_MarketIndexSummary>>);
impl T_MarketIndexSummary {
    pub fn new(f_url: crate::wire::WireText, f_title: super::MaybeMissing<crate::public_types::port_types_7f323fe93dec::T_LocalizedText>, f_description: super::MaybeMissing<crate::public_types::port_types_7f323fe93dec::T_LocalizedText>, f_error: super::MaybeMissing<crate::wire::WireText>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_MarketIndexSummary{identity: std::rc::Rc::new(()), f_url, f_title, f_description, f_error})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_url(&self)->crate::wire::WireText{self.0.borrow().f_url.clone()}
    pub fn f_title(&self)->super::MaybeMissing<crate::public_types::port_types_7f323fe93dec::T_LocalizedText>{self.0.borrow().f_title.clone()}
    pub fn f_description(&self)->super::MaybeMissing<crate::public_types::port_types_7f323fe93dec::T_LocalizedText>{self.0.borrow().f_description.clone()}
    pub fn f_error(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_error.clone()}
}


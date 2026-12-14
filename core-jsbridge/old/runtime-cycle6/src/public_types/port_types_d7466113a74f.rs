#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_WebProviderInfo {
    identity: std::rc::Rc<()>,
    f_id: crate::wire::WireText,
    f_title: super::MaybeMissing<crate::wire::WireText>,
    f_description: super::MaybeMissing<crate::public_types::port_types_7f323fe93dec::T_LocalizedText>,
}
#[derive(Clone)] pub struct T_WebProviderInfo(std::rc::Rc<std::cell::RefCell<D_WebProviderInfo>>);
impl T_WebProviderInfo {
    pub fn new(f_id: crate::wire::WireText, f_title: super::MaybeMissing<crate::wire::WireText>, f_description: super::MaybeMissing<crate::public_types::port_types_7f323fe93dec::T_LocalizedText>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_WebProviderInfo{identity: std::rc::Rc::new(()), f_id, f_title, f_description})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_id(&self)->crate::wire::WireText{self.0.borrow().f_id.clone()}
    pub fn f_title(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_title.clone()}
    pub fn f_description(&self)->super::MaybeMissing<crate::public_types::port_types_7f323fe93dec::T_LocalizedText>{self.0.borrow().f_description.clone()}
}

struct D_WebProviderList {
    identity: std::rc::Rc<()>,
    f_search: super::ReadonlyArray<crate::public_types::port_types_d7466113a74f::T_WebProviderInfo>,
    f_fetch: super::ReadonlyArray<crate::public_types::port_types_d7466113a74f::T_WebProviderInfo>,
}
#[derive(Clone)] pub struct T_WebProviderList(std::rc::Rc<std::cell::RefCell<D_WebProviderList>>);
impl T_WebProviderList {
    pub fn new(f_search: super::ReadonlyArray<crate::public_types::port_types_d7466113a74f::T_WebProviderInfo>, f_fetch: super::ReadonlyArray<crate::public_types::port_types_d7466113a74f::T_WebProviderInfo>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_WebProviderList{identity: std::rc::Rc::new(()), f_search, f_fetch})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_search(&self)->super::ReadonlyArray<crate::public_types::port_types_d7466113a74f::T_WebProviderInfo>{self.0.borrow().f_search.clone()}
    pub fn f_fetch(&self)->super::ReadonlyArray<crate::public_types::port_types_d7466113a74f::T_WebProviderInfo>{self.0.borrow().f_fetch.clone()}
}


#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct B_N_Display_0 {
    identity: std::rc::Rc<()>,
    f_keywords: super::ReadonlyArray<crate::wire::WireText>,
}
#[derive(Clone)] pub struct N_Display_0(std::rc::Rc<std::cell::RefCell<B_N_Display_0>>);
impl N_Display_0 {
    pub fn new(f_keywords: super::ReadonlyArray<crate::wire::WireText>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_Display_0{identity: std::rc::Rc::new(()), f_keywords})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_keywords(&self)->super::ReadonlyArray<crate::wire::WireText>{self.0.borrow().f_keywords.clone()}
}
pub struct Z_N_Display_0 {
    f_keywords: super::FrozenArray<crate::wire::WireText>,
}
impl Z_N_Display_0 {
    pub fn new(f_keywords: super::FrozenArray<crate::wire::WireText>)->Self{Self{f_keywords}}
    pub fn f_keywords(&self)->&super::FrozenArray<crate::wire::WireText>{&self.f_keywords}
}

struct D_Display {
    identity: std::rc::Rc<()>,
    f_title: super::MaybeMissing<crate::public_types::port_types_7f323fe93dec::T_LocalizedText>,
    f_description: super::MaybeMissing<crate::public_types::port_types_7f323fe93dec::T_LocalizedText>,
    f_icon: super::MaybeMissing<crate::wire::WireText>,
    f_author: super::MaybeMissing<crate::wire::WireText>,
    f_homepage: super::MaybeMissing<crate::wire::WireText>,
    f_repository: super::MaybeMissing<crate::public_types::port_types_204fb3930965::T_MarketRepository>,
    f_metadata: super::MaybeMissing<crate::public_types::port_metadata_2e26aa018653::N_Display_0>,
}
#[derive(Clone)] pub struct T_Display(std::rc::Rc<std::cell::RefCell<D_Display>>);
impl T_Display {
    pub fn new(f_title: super::MaybeMissing<crate::public_types::port_types_7f323fe93dec::T_LocalizedText>, f_description: super::MaybeMissing<crate::public_types::port_types_7f323fe93dec::T_LocalizedText>, f_icon: super::MaybeMissing<crate::wire::WireText>, f_author: super::MaybeMissing<crate::wire::WireText>, f_homepage: super::MaybeMissing<crate::wire::WireText>, f_repository: super::MaybeMissing<crate::public_types::port_types_204fb3930965::T_MarketRepository>, f_metadata: super::MaybeMissing<crate::public_types::port_metadata_2e26aa018653::N_Display_0>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_Display{identity: std::rc::Rc::new(()), f_title, f_description, f_icon, f_author, f_homepage, f_repository, f_metadata})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_title(&self)->super::MaybeMissing<crate::public_types::port_types_7f323fe93dec::T_LocalizedText>{self.0.borrow().f_title.clone()}
    pub fn f_description(&self)->super::MaybeMissing<crate::public_types::port_types_7f323fe93dec::T_LocalizedText>{self.0.borrow().f_description.clone()}
    pub fn f_icon(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_icon.clone()}
    pub fn f_author(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_author.clone()}
    pub fn f_homepage(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_homepage.clone()}
    pub fn f_repository(&self)->super::MaybeMissing<crate::public_types::port_types_204fb3930965::T_MarketRepository>{self.0.borrow().f_repository.clone()}
    pub fn f_metadata(&self)->super::MaybeMissing<crate::public_types::port_metadata_2e26aa018653::N_Display_0>{self.0.borrow().f_metadata.clone()}
}

struct D_DisplayOptions {
    identity: std::rc::Rc<()>,
    f_inlineBytes: f64,
    f_warn: super::NativeCallable<super::Unknown, (crate::wire::WireText,), Vec<super::Unknown>, super::IgnoredReturn>,
}
#[derive(Clone)] pub struct T_DisplayOptions(std::rc::Rc<std::cell::RefCell<D_DisplayOptions>>);
impl T_DisplayOptions {
    pub fn new(f_inlineBytes: f64, f_warn: super::NativeCallable<super::Unknown, (crate::wire::WireText,), Vec<super::Unknown>, super::IgnoredReturn>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_DisplayOptions{identity: std::rc::Rc::new(()), f_inlineBytes, f_warn})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_inlineBytes(&self)->f64{self.0.borrow().f_inlineBytes.clone()}
    pub fn f_warn(&self)->super::NativeCallable<super::Unknown, (crate::wire::WireText,), Vec<super::Unknown>, super::IgnoredReturn>{self.0.borrow().f_warn.clone()}
}


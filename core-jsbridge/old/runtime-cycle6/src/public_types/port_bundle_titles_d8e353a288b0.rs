#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_BundleTitleMeta {
    identity: std::rc::Rc<()>,
    f_title: super::MaybeMissing<super::Unknown>,
}
#[derive(Clone)] pub struct T_BundleTitleMeta(std::rc::Rc<std::cell::RefCell<D_BundleTitleMeta>>);
impl T_BundleTitleMeta {
    pub fn new(f_title: super::MaybeMissing<super::Unknown>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_BundleTitleMeta{identity: std::rc::Rc::new(()), f_title})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_title(&self)->super::MaybeMissing<super::Unknown>{self.0.borrow().f_title.clone()}
}

struct D_BundleTitleBundle {
    identity: std::rc::Rc<()>,
    f_name: super::MaybeMissing<crate::wire::WireText>,
    f_meta: super::MaybeMissing<crate::public_types::port_bundle_titles_d8e353a288b0::T_BundleTitleMeta>,
    f_rows: super::MaybeMissing<super::ReadonlyArray<crate::public_types::port_bundle_titles_d8e353a288b0::T_BundleTitleRow>>,
}
#[derive(Clone)] pub struct T_BundleTitleBundle(std::rc::Rc<std::cell::RefCell<D_BundleTitleBundle>>);
impl T_BundleTitleBundle {
    pub fn new(f_name: super::MaybeMissing<crate::wire::WireText>, f_meta: super::MaybeMissing<crate::public_types::port_bundle_titles_d8e353a288b0::T_BundleTitleMeta>, f_rows: super::MaybeMissing<super::ReadonlyArray<crate::public_types::port_bundle_titles_d8e353a288b0::T_BundleTitleRow>>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_BundleTitleBundle{identity: std::rc::Rc::new(()), f_name, f_meta, f_rows})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_name(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_name.clone()}
    pub fn f_meta(&self)->super::MaybeMissing<crate::public_types::port_bundle_titles_d8e353a288b0::T_BundleTitleMeta>{self.0.borrow().f_meta.clone()}
    pub fn f_rows(&self)->super::MaybeMissing<super::ReadonlyArray<crate::public_types::port_bundle_titles_d8e353a288b0::T_BundleTitleRow>>{self.0.borrow().f_rows.clone()}
}

struct D_BundleTitleRow {
    identity: std::rc::Rc<()>,
    f_moduleName: super::MaybeMissing<crate::wire::WireText>,
}
#[derive(Clone)] pub struct T_BundleTitleRow(std::rc::Rc<std::cell::RefCell<D_BundleTitleRow>>);
impl T_BundleTitleRow {
    pub fn new(f_moduleName: super::MaybeMissing<crate::wire::WireText>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_BundleTitleRow{identity: std::rc::Rc::new(()), f_moduleName})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_moduleName(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_moduleName.clone()}
}
pub struct F_BundleTitleRow {
    f_moduleName: super::MaybeMissing<crate::wire::WireText>,
}
impl F_BundleTitleRow {
    pub fn new(f_moduleName: super::MaybeMissing<crate::wire::WireText>)->Self{Self{f_moduleName}}
    pub fn f_moduleName(&self)->&super::MaybeMissing<crate::wire::WireText>{&self.f_moduleName}
}


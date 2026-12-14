#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct B_N_PluginReferenceInfo_0 {
    identity: std::rc::Rc<()>,
    f_rowId: crate::wire::WireText,
    f_moduleName: crate::wire::WireText,
    f_enabled: super::MaybeMissing<bool>,
    f_fiberPhase: super::MaybeMissing<super::Nullable<crate::wire::WireText>>,
}
#[derive(Clone)] pub struct N_PluginReferenceInfo_0(std::rc::Rc<std::cell::RefCell<B_N_PluginReferenceInfo_0>>);
impl N_PluginReferenceInfo_0 {
    pub fn new(f_rowId: crate::wire::WireText, f_moduleName: crate::wire::WireText, f_enabled: super::MaybeMissing<bool>, f_fiberPhase: super::MaybeMissing<super::Nullable<crate::wire::WireText>>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_PluginReferenceInfo_0{identity: std::rc::Rc::new(()), f_rowId, f_moduleName, f_enabled, f_fiberPhase})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_rowId(&self)->crate::wire::WireText{self.0.borrow().f_rowId.clone()}
    pub fn f_moduleName(&self)->crate::wire::WireText{self.0.borrow().f_moduleName.clone()}
    pub fn f_enabled(&self)->super::MaybeMissing<bool>{self.0.borrow().f_enabled.clone()}
    pub fn f_fiberPhase(&self)->super::MaybeMissing<super::Nullable<crate::wire::WireText>>{self.0.borrow().f_fiberPhase.clone()}
}
pub struct Z_N_PluginReferenceInfo_0 {
    f_rowId: crate::wire::WireText,
    f_moduleName: crate::wire::WireText,
    f_enabled: super::MaybeMissing<bool>,
    f_fiberPhase: super::MaybeMissing<super::Nullable<crate::wire::WireText>>,
}
impl Z_N_PluginReferenceInfo_0 {
    pub fn new(f_rowId: crate::wire::WireText, f_moduleName: crate::wire::WireText, f_enabled: super::MaybeMissing<bool>, f_fiberPhase: super::MaybeMissing<super::Nullable<crate::wire::WireText>>)->Self{Self{f_rowId, f_moduleName, f_enabled, f_fiberPhase}}
    pub fn f_rowId(&self)->&crate::wire::WireText{&self.f_rowId}
    pub fn f_moduleName(&self)->&crate::wire::WireText{&self.f_moduleName}
    pub fn f_enabled(&self)->&super::MaybeMissing<bool>{&self.f_enabled}
    pub fn f_fiberPhase(&self)->&super::MaybeMissing<super::Nullable<crate::wire::WireText>>{&self.f_fiberPhase}
}

struct D_PluginReferenceInfo {
    identity: std::rc::Rc<()>,
    f_packageName: crate::wire::WireText,
    f_label: crate::wire::WireText,
    f_title: super::MaybeMissing<super::MaybeUndefined<crate::public_types::port_types_7f323fe93dec::T_LocalizedText>>,
    f_version: super::MaybeMissing<crate::wire::WireText>,
    f_availability: super::MaybeMissing<crate::public_types::S_9350c3e45983639c750cce76e69716abcedd5fcd7584a6b8ff2fa778850afa8f>,
    f_installed: super::MaybeMissing<bool>,
    f_selected: super::MaybeMissing<bool>,
    f_packageDir: super::MaybeMissing<crate::wire::WireText>,
    f_manifestPath: super::MaybeMissing<crate::wire::WireText>,
    f_readmePath: super::MaybeMissing<crate::wire::WireText>,
    f_insideWorkspace: super::MaybeMissing<crate::wire::LiteralBool<true>>,
    f_rowCount: f64,
    f_rows: super::ReadonlyArray<crate::public_types::port_plugin_reference_325dd64ea2ab::N_PluginReferenceInfo_0>,
    f_rowsTruncated: super::MaybeMissing<crate::wire::LiteralBool<true>>,
    f_error: super::MaybeMissing<crate::wire::WireText>,
}
#[derive(Clone)] pub struct T_PluginReferenceInfo(std::rc::Rc<std::cell::RefCell<D_PluginReferenceInfo>>);
impl T_PluginReferenceInfo {
    pub fn new(f_packageName: crate::wire::WireText, f_label: crate::wire::WireText, f_title: super::MaybeMissing<super::MaybeUndefined<crate::public_types::port_types_7f323fe93dec::T_LocalizedText>>, f_version: super::MaybeMissing<crate::wire::WireText>, f_availability: super::MaybeMissing<crate::public_types::S_9350c3e45983639c750cce76e69716abcedd5fcd7584a6b8ff2fa778850afa8f>, f_installed: super::MaybeMissing<bool>, f_selected: super::MaybeMissing<bool>, f_packageDir: super::MaybeMissing<crate::wire::WireText>, f_manifestPath: super::MaybeMissing<crate::wire::WireText>, f_readmePath: super::MaybeMissing<crate::wire::WireText>, f_insideWorkspace: super::MaybeMissing<crate::wire::LiteralBool<true>>, f_rowCount: f64, f_rows: super::ReadonlyArray<crate::public_types::port_plugin_reference_325dd64ea2ab::N_PluginReferenceInfo_0>, f_rowsTruncated: super::MaybeMissing<crate::wire::LiteralBool<true>>, f_error: super::MaybeMissing<crate::wire::WireText>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_PluginReferenceInfo{identity: std::rc::Rc::new(()), f_packageName, f_label, f_title, f_version, f_availability, f_installed, f_selected, f_packageDir, f_manifestPath, f_readmePath, f_insideWorkspace, f_rowCount, f_rows, f_rowsTruncated, f_error})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_packageName(&self)->crate::wire::WireText{self.0.borrow().f_packageName.clone()}
    pub fn f_label(&self)->crate::wire::WireText{self.0.borrow().f_label.clone()}
    pub fn f_title(&self)->super::MaybeMissing<super::MaybeUndefined<crate::public_types::port_types_7f323fe93dec::T_LocalizedText>>{self.0.borrow().f_title.clone()}
    pub fn f_version(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_version.clone()}
    pub fn f_availability(&self)->super::MaybeMissing<crate::public_types::S_9350c3e45983639c750cce76e69716abcedd5fcd7584a6b8ff2fa778850afa8f>{self.0.borrow().f_availability.clone()}
    pub fn f_installed(&self)->super::MaybeMissing<bool>{self.0.borrow().f_installed.clone()}
    pub fn f_selected(&self)->super::MaybeMissing<bool>{self.0.borrow().f_selected.clone()}
    pub fn f_packageDir(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_packageDir.clone()}
    pub fn f_manifestPath(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_manifestPath.clone()}
    pub fn f_readmePath(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_readmePath.clone()}
    pub fn f_insideWorkspace(&self)->super::MaybeMissing<crate::wire::LiteralBool<true>>{self.0.borrow().f_insideWorkspace.clone()}
    pub fn f_rowCount(&self)->f64{self.0.borrow().f_rowCount.clone()}
    pub fn f_rows(&self)->super::ReadonlyArray<crate::public_types::port_plugin_reference_325dd64ea2ab::N_PluginReferenceInfo_0>{self.0.borrow().f_rows.clone()}
    pub fn f_rowsTruncated(&self)->super::MaybeMissing<crate::wire::LiteralBool<true>>{self.0.borrow().f_rowsTruncated.clone()}
    pub fn f_error(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_error.clone()}
}


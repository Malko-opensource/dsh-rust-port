#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_BundleRowInfo {
    identity: std::rc::Rc<()>,
    f_rowId: crate::wire::WireText,
    f_moduleName: crate::wire::WireText,
    f_meta: super::MaybeMissing<crate::public_types::port_types_7f323fe93dec::T_PluginLocalizedMeta>,
    f_entryId: super::MaybeMissing<crate::brands::port_types_f6f9bbd05c16::T_PluginEntryId>,
}
#[derive(Clone)] pub struct T_BundleRowInfo(std::rc::Rc<std::cell::RefCell<D_BundleRowInfo>>);
impl T_BundleRowInfo {
    pub fn new(f_rowId: crate::wire::WireText, f_moduleName: crate::wire::WireText, f_meta: super::MaybeMissing<crate::public_types::port_types_7f323fe93dec::T_PluginLocalizedMeta>, f_entryId: super::MaybeMissing<crate::brands::port_types_f6f9bbd05c16::T_PluginEntryId>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_BundleRowInfo{identity: std::rc::Rc::new(()), f_rowId, f_moduleName, f_meta, f_entryId})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_rowId(&self)->crate::wire::WireText{self.0.borrow().f_rowId.clone()}
    pub fn set_f_rowId(&self,value:crate::wire::WireText){self.0.borrow_mut().f_rowId=value;}
    pub fn f_moduleName(&self)->crate::wire::WireText{self.0.borrow().f_moduleName.clone()}
    pub fn set_f_moduleName(&self,value:crate::wire::WireText){self.0.borrow_mut().f_moduleName=value;}
    pub fn f_meta(&self)->super::MaybeMissing<crate::public_types::port_types_7f323fe93dec::T_PluginLocalizedMeta>{self.0.borrow().f_meta.clone()}
    pub fn set_f_meta(&self,value:super::MaybeMissing<crate::public_types::port_types_7f323fe93dec::T_PluginLocalizedMeta>){self.0.borrow_mut().f_meta=value;}
    pub fn f_entryId(&self)->super::MaybeMissing<crate::brands::port_types_f6f9bbd05c16::T_PluginEntryId>{self.0.borrow().f_entryId.clone()}
    pub fn set_f_entryId(&self,value:super::MaybeMissing<crate::brands::port_types_f6f9bbd05c16::T_PluginEntryId>){self.0.borrow_mut().f_entryId=value;}
}

struct B_N_BundleInfo_0 {
    identity: std::rc::Rc<()>,
    f_spec: crate::wire::WireText,
    f_version: crate::wire::WireText,
}
#[derive(Clone)] pub struct N_BundleInfo_0(std::rc::Rc<std::cell::RefCell<B_N_BundleInfo_0>>);
impl N_BundleInfo_0 {
    pub fn new(f_spec: crate::wire::WireText, f_version: crate::wire::WireText)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_BundleInfo_0{identity: std::rc::Rc::new(()), f_spec, f_version})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_spec(&self)->crate::wire::WireText{self.0.borrow().f_spec.clone()}
    pub fn set_f_spec(&self,value:crate::wire::WireText){self.0.borrow_mut().f_spec=value;}
    pub fn f_version(&self)->crate::wire::WireText{self.0.borrow().f_version.clone()}
    pub fn set_f_version(&self,value:crate::wire::WireText){self.0.borrow_mut().f_version=value;}
}
pub struct Z_N_BundleInfo_0 {
    f_spec: crate::wire::WireText,
    f_version: crate::wire::WireText,
}
impl Z_N_BundleInfo_0 {
    pub fn new(f_spec: crate::wire::WireText, f_version: crate::wire::WireText)->Self{Self{f_spec, f_version}}
    pub fn f_spec(&self)->&crate::wire::WireText{&self.f_spec}
    pub fn f_version(&self)->&crate::wire::WireText{&self.f_version}
}

struct D_BundleInfo {
    identity: std::rc::Rc<()>,
    f_name: crate::wire::WireText,
    f_official: bool,
    f_availability: crate::public_types::S_9350c3e45983639c750cce76e69716abcedd5fcd7584a6b8ff2fa778850afa8f,
    f_installTarget: super::MaybeMissing<crate::public_types::port_types_cf1e3fe8b033::N_BundleInfo_0>,
    f_version: super::MaybeMissing<crate::wire::WireText>,
    f_meta: super::MaybeMissing<crate::public_types::port_types_7f323fe93dec::T_PluginLocalizedMeta>,
    f_description: super::MaybeMissing<crate::wire::WireText>,
    f_listedByDefault: super::MaybeMissing<bool>,
    f_enabled: bool,
    f_installed: bool,
    f_source: super::MaybeMissing<crate::wire::WireText>,
    f_optional: bool,
    f_removable: bool,
    f_update: super::MaybeMissing<crate::public_types::S_5c2ea296fc6527b692e16fcff4ae75955ef462228ef891d6a27ad063b197728c>,
    f_readOnlyReason: super::MaybeMissing<crate::contracts::port_types_cf1e3fe8b033::T_ReadOnlyReason>,
    f_error: super::MaybeMissing<crate::public_types::port_types_cf1e3fe8b033::T_ManagementError>,
    f_rows: super::NativeArray<crate::public_types::port_types_cf1e3fe8b033::T_BundleRowInfo>,
    f_overrides: super::NativeArray<crate::wire::WireText>,
}
#[derive(Clone)] pub struct T_BundleInfo(std::rc::Rc<std::cell::RefCell<D_BundleInfo>>);
impl T_BundleInfo {
    pub fn new(f_name: crate::wire::WireText, f_official: bool, f_availability: crate::public_types::S_9350c3e45983639c750cce76e69716abcedd5fcd7584a6b8ff2fa778850afa8f, f_installTarget: super::MaybeMissing<crate::public_types::port_types_cf1e3fe8b033::N_BundleInfo_0>, f_version: super::MaybeMissing<crate::wire::WireText>, f_meta: super::MaybeMissing<crate::public_types::port_types_7f323fe93dec::T_PluginLocalizedMeta>, f_description: super::MaybeMissing<crate::wire::WireText>, f_listedByDefault: super::MaybeMissing<bool>, f_enabled: bool, f_installed: bool, f_source: super::MaybeMissing<crate::wire::WireText>, f_optional: bool, f_removable: bool, f_update: super::MaybeMissing<crate::public_types::S_5c2ea296fc6527b692e16fcff4ae75955ef462228ef891d6a27ad063b197728c>, f_readOnlyReason: super::MaybeMissing<crate::contracts::port_types_cf1e3fe8b033::T_ReadOnlyReason>, f_error: super::MaybeMissing<crate::public_types::port_types_cf1e3fe8b033::T_ManagementError>, f_rows: super::NativeArray<crate::public_types::port_types_cf1e3fe8b033::T_BundleRowInfo>, f_overrides: super::NativeArray<crate::wire::WireText>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_BundleInfo{identity: std::rc::Rc::new(()), f_name, f_official, f_availability, f_installTarget, f_version, f_meta, f_description, f_listedByDefault, f_enabled, f_installed, f_source, f_optional, f_removable, f_update, f_readOnlyReason, f_error, f_rows, f_overrides})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_name(&self)->crate::wire::WireText{self.0.borrow().f_name.clone()}
    pub fn set_f_name(&self,value:crate::wire::WireText){self.0.borrow_mut().f_name=value;}
    pub fn f_official(&self)->bool{self.0.borrow().f_official.clone()}
    pub fn set_f_official(&self,value:bool){self.0.borrow_mut().f_official=value;}
    pub fn f_availability(&self)->crate::public_types::S_9350c3e45983639c750cce76e69716abcedd5fcd7584a6b8ff2fa778850afa8f{self.0.borrow().f_availability.clone()}
    pub fn set_f_availability(&self,value:crate::public_types::S_9350c3e45983639c750cce76e69716abcedd5fcd7584a6b8ff2fa778850afa8f){self.0.borrow_mut().f_availability=value;}
    pub fn f_installTarget(&self)->super::MaybeMissing<crate::public_types::port_types_cf1e3fe8b033::N_BundleInfo_0>{self.0.borrow().f_installTarget.clone()}
    pub fn set_f_installTarget(&self,value:super::MaybeMissing<crate::public_types::port_types_cf1e3fe8b033::N_BundleInfo_0>){self.0.borrow_mut().f_installTarget=value;}
    pub fn f_version(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_version.clone()}
    pub fn set_f_version(&self,value:super::MaybeMissing<crate::wire::WireText>){self.0.borrow_mut().f_version=value;}
    pub fn f_meta(&self)->super::MaybeMissing<crate::public_types::port_types_7f323fe93dec::T_PluginLocalizedMeta>{self.0.borrow().f_meta.clone()}
    pub fn set_f_meta(&self,value:super::MaybeMissing<crate::public_types::port_types_7f323fe93dec::T_PluginLocalizedMeta>){self.0.borrow_mut().f_meta=value;}
    pub fn f_description(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_description.clone()}
    pub fn set_f_description(&self,value:super::MaybeMissing<crate::wire::WireText>){self.0.borrow_mut().f_description=value;}
    pub fn f_listedByDefault(&self)->super::MaybeMissing<bool>{self.0.borrow().f_listedByDefault.clone()}
    pub fn set_f_listedByDefault(&self,value:super::MaybeMissing<bool>){self.0.borrow_mut().f_listedByDefault=value;}
    pub fn f_enabled(&self)->bool{self.0.borrow().f_enabled.clone()}
    pub fn set_f_enabled(&self,value:bool){self.0.borrow_mut().f_enabled=value;}
    pub fn f_installed(&self)->bool{self.0.borrow().f_installed.clone()}
    pub fn set_f_installed(&self,value:bool){self.0.borrow_mut().f_installed=value;}
    pub fn f_source(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_source.clone()}
    pub fn set_f_source(&self,value:super::MaybeMissing<crate::wire::WireText>){self.0.borrow_mut().f_source=value;}
    pub fn f_optional(&self)->bool{self.0.borrow().f_optional.clone()}
    pub fn set_f_optional(&self,value:bool){self.0.borrow_mut().f_optional=value;}
    pub fn f_removable(&self)->bool{self.0.borrow().f_removable.clone()}
    pub fn set_f_removable(&self,value:bool){self.0.borrow_mut().f_removable=value;}
    pub fn f_update(&self)->super::MaybeMissing<crate::public_types::S_5c2ea296fc6527b692e16fcff4ae75955ef462228ef891d6a27ad063b197728c>{self.0.borrow().f_update.clone()}
    pub fn set_f_update(&self,value:super::MaybeMissing<crate::public_types::S_5c2ea296fc6527b692e16fcff4ae75955ef462228ef891d6a27ad063b197728c>){self.0.borrow_mut().f_update=value;}
    pub fn f_readOnlyReason(&self)->super::MaybeMissing<crate::contracts::port_types_cf1e3fe8b033::T_ReadOnlyReason>{self.0.borrow().f_readOnlyReason.clone()}
    pub fn set_f_readOnlyReason(&self,value:super::MaybeMissing<crate::contracts::port_types_cf1e3fe8b033::T_ReadOnlyReason>){self.0.borrow_mut().f_readOnlyReason=value;}
    pub fn f_error(&self)->super::MaybeMissing<crate::public_types::port_types_cf1e3fe8b033::T_ManagementError>{self.0.borrow().f_error.clone()}
    pub fn set_f_error(&self,value:super::MaybeMissing<crate::public_types::port_types_cf1e3fe8b033::T_ManagementError>){self.0.borrow_mut().f_error=value;}
    pub fn f_rows(&self)->super::NativeArray<crate::public_types::port_types_cf1e3fe8b033::T_BundleRowInfo>{self.0.borrow().f_rows.clone()}
    pub fn set_f_rows(&self,value:super::NativeArray<crate::public_types::port_types_cf1e3fe8b033::T_BundleRowInfo>){self.0.borrow_mut().f_rows=value;}
    pub fn f_overrides(&self)->super::NativeArray<crate::wire::WireText>{self.0.borrow().f_overrides.clone()}
    pub fn set_f_overrides(&self,value:super::NativeArray<crate::wire::WireText>){self.0.borrow_mut().f_overrides=value;}
}

struct D_ManagementError {
    identity: std::rc::Rc<()>,
    f_code: crate::public_types::S_6a316dafbde30a6cf7fd0290f5adf135b0a1e7be084ed906067e160e91509eb6,
    f_diagnostic: super::MaybeMissing<crate::wire::WireText>,
    f_incompatible: super::MaybeMissing<super::NativeArray<crate::public_types::port_types_cf1e3fe8b033::T_IncompatiblePlugin>>,
    f_platforms: super::MaybeMissing<super::NativeArray<crate::wire::WireText>>,
}
#[derive(Clone)] pub struct T_ManagementError(std::rc::Rc<std::cell::RefCell<D_ManagementError>>);
impl T_ManagementError {
    pub fn new(f_code: crate::public_types::S_6a316dafbde30a6cf7fd0290f5adf135b0a1e7be084ed906067e160e91509eb6, f_diagnostic: super::MaybeMissing<crate::wire::WireText>, f_incompatible: super::MaybeMissing<super::NativeArray<crate::public_types::port_types_cf1e3fe8b033::T_IncompatiblePlugin>>, f_platforms: super::MaybeMissing<super::NativeArray<crate::wire::WireText>>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_ManagementError{identity: std::rc::Rc::new(()), f_code, f_diagnostic, f_incompatible, f_platforms})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_code(&self)->crate::public_types::S_6a316dafbde30a6cf7fd0290f5adf135b0a1e7be084ed906067e160e91509eb6{self.0.borrow().f_code.clone()}
    pub fn set_f_code(&self,value:crate::public_types::S_6a316dafbde30a6cf7fd0290f5adf135b0a1e7be084ed906067e160e91509eb6){self.0.borrow_mut().f_code=value;}
    pub fn f_diagnostic(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_diagnostic.clone()}
    pub fn set_f_diagnostic(&self,value:super::MaybeMissing<crate::wire::WireText>){self.0.borrow_mut().f_diagnostic=value;}
    pub fn f_incompatible(&self)->super::MaybeMissing<super::NativeArray<crate::public_types::port_types_cf1e3fe8b033::T_IncompatiblePlugin>>{self.0.borrow().f_incompatible.clone()}
    pub fn set_f_incompatible(&self,value:super::MaybeMissing<super::NativeArray<crate::public_types::port_types_cf1e3fe8b033::T_IncompatiblePlugin>>){self.0.borrow_mut().f_incompatible=value;}
    pub fn f_platforms(&self)->super::MaybeMissing<super::NativeArray<crate::wire::WireText>>{self.0.borrow().f_platforms.clone()}
    pub fn set_f_platforms(&self,value:super::MaybeMissing<super::NativeArray<crate::wire::WireText>>){self.0.borrow_mut().f_platforms=value;}
}

struct D_IncompatiblePlugin {
    identity: std::rc::Rc<()>,
    f_name: crate::wire::WireText,
    f_version: crate::wire::WireText,
    f_runtimeVersion: crate::wire::WireText,
    f_requirements: super::Dictionary<crate::wire::WireText>,
}
#[derive(Clone)] pub struct T_IncompatiblePlugin(std::rc::Rc<std::cell::RefCell<D_IncompatiblePlugin>>);
impl T_IncompatiblePlugin {
    pub fn new(f_name: crate::wire::WireText, f_version: crate::wire::WireText, f_runtimeVersion: crate::wire::WireText, f_requirements: super::Dictionary<crate::wire::WireText>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_IncompatiblePlugin{identity: std::rc::Rc::new(()), f_name, f_version, f_runtimeVersion, f_requirements})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_name(&self)->crate::wire::WireText{self.0.borrow().f_name.clone()}
    pub fn set_f_name(&self,value:crate::wire::WireText){self.0.borrow_mut().f_name=value;}
    pub fn f_version(&self)->crate::wire::WireText{self.0.borrow().f_version.clone()}
    pub fn set_f_version(&self,value:crate::wire::WireText){self.0.borrow_mut().f_version=value;}
    pub fn f_runtimeVersion(&self)->crate::wire::WireText{self.0.borrow().f_runtimeVersion.clone()}
    pub fn set_f_runtimeVersion(&self,value:crate::wire::WireText){self.0.borrow_mut().f_runtimeVersion=value;}
    pub fn f_requirements(&self)->super::Dictionary<crate::wire::WireText>{self.0.borrow().f_requirements.clone()}
    pub fn set_f_requirements(&self,value:super::Dictionary<crate::wire::WireText>){self.0.borrow_mut().f_requirements=value;}
}


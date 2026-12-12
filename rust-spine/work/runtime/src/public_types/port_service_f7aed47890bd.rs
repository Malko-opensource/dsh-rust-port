#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_PluginPackage {
    identity: std::rc::Rc<()>,
    f_name: crate::wire::WireText,
    f_version: super::MaybeUndefined<crate::wire::WireText>,
    f_dir: crate::wire::WireText,
    f_manifestPath: crate::wire::WireText,
    f_manifest: super::Dictionary<super::Unknown>,
}
#[derive(Clone)] pub struct T_PluginPackage(std::rc::Rc<std::cell::RefCell<D_PluginPackage>>);
impl T_PluginPackage {
    pub fn new(f_name: crate::wire::WireText, f_version: super::MaybeUndefined<crate::wire::WireText>, f_dir: crate::wire::WireText, f_manifestPath: crate::wire::WireText, f_manifest: super::Dictionary<super::Unknown>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_PluginPackage{identity: std::rc::Rc::new(()), f_name, f_version, f_dir, f_manifestPath, f_manifest})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_name(&self)->crate::wire::WireText{self.0.borrow().f_name.clone()}
    pub fn set_f_name(&self,value:crate::wire::WireText){self.0.borrow_mut().f_name=value;}
    pub fn f_version(&self)->super::MaybeUndefined<crate::wire::WireText>{self.0.borrow().f_version.clone()}
    pub fn set_f_version(&self,value:super::MaybeUndefined<crate::wire::WireText>){self.0.borrow_mut().f_version=value;}
    pub fn f_dir(&self)->crate::wire::WireText{self.0.borrow().f_dir.clone()}
    pub fn set_f_dir(&self,value:crate::wire::WireText){self.0.borrow_mut().f_dir=value;}
    pub fn f_manifestPath(&self)->crate::wire::WireText{self.0.borrow().f_manifestPath.clone()}
    pub fn set_f_manifestPath(&self,value:crate::wire::WireText){self.0.borrow_mut().f_manifestPath=value;}
    pub fn f_manifest(&self)->super::Dictionary<super::Unknown>{self.0.borrow().f_manifest.clone()}
    pub fn set_f_manifest(&self,value:super::Dictionary<super::Unknown>){self.0.borrow_mut().f_manifest=value;}
}

struct D_PluginPackagesConfig {
    identity: std::rc::Rc<()>,
    f_resolution: super::MaybeMissing<crate::public_types::port_profile_8e680696709e::T_RuntimeResolution>,
}
#[derive(Clone)] pub struct T_PluginPackagesConfig(std::rc::Rc<std::cell::RefCell<D_PluginPackagesConfig>>);
impl T_PluginPackagesConfig {
    pub fn new(f_resolution: super::MaybeMissing<crate::public_types::port_profile_8e680696709e::T_RuntimeResolution>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_PluginPackagesConfig{identity: std::rc::Rc::new(()), f_resolution})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_resolution(&self)->super::MaybeMissing<crate::public_types::port_profile_8e680696709e::T_RuntimeResolution>{self.0.borrow().f_resolution.clone()}
    pub fn set_f_resolution(&self,value:super::MaybeMissing<crate::public_types::port_profile_8e680696709e::T_RuntimeResolution>){self.0.borrow_mut().f_resolution=value;}
}
pub struct F_PluginPackagesConfig {
    f_resolution: super::MaybeMissing<super::Snapshot<crate::public_types::port_profile_8e680696709e::F_RuntimeResolution>>,
}
impl F_PluginPackagesConfig {
    pub fn new(f_resolution: super::MaybeMissing<super::Snapshot<crate::public_types::port_profile_8e680696709e::F_RuntimeResolution>>)->Self{Self{f_resolution}}
    pub fn f_resolution(&self)->&super::MaybeMissing<super::Snapshot<crate::public_types::port_profile_8e680696709e::F_RuntimeResolution>>{&self.f_resolution}
}


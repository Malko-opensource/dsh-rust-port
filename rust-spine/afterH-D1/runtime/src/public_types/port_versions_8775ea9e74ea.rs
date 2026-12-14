#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct B_N_VersionFacts_0 {
    identity: std::rc::Rc<()>,
    f_name: crate::wire::WireText,
    f_version: crate::wire::WireText,
    f_engines: super::MaybeMissing<super::Unknown>,
    f_peerDependencies: super::MaybeMissing<super::Unknown>,
}
#[derive(Clone)] pub struct N_VersionFacts_0(std::rc::Rc<std::cell::RefCell<B_N_VersionFacts_0>>);
impl N_VersionFacts_0 {
    pub fn new(f_name: crate::wire::WireText, f_version: crate::wire::WireText, f_engines: super::MaybeMissing<super::Unknown>, f_peerDependencies: super::MaybeMissing<super::Unknown>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_VersionFacts_0{identity: std::rc::Rc::new(()), f_name, f_version, f_engines, f_peerDependencies})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_name(&self)->crate::wire::WireText{self.0.borrow().f_name.clone()}
    pub fn set_f_name(&self,value:crate::wire::WireText){self.0.borrow_mut().f_name=value;}
    pub fn f_version(&self)->crate::wire::WireText{self.0.borrow().f_version.clone()}
    pub fn set_f_version(&self,value:crate::wire::WireText){self.0.borrow_mut().f_version=value;}
    pub fn f_engines(&self)->super::MaybeMissing<super::Unknown>{self.0.borrow().f_engines.clone()}
    pub fn set_f_engines(&self,value:super::MaybeMissing<super::Unknown>){self.0.borrow_mut().f_engines=value;}
    pub fn f_peerDependencies(&self)->super::MaybeMissing<super::Unknown>{self.0.borrow().f_peerDependencies.clone()}
    pub fn set_f_peerDependencies(&self,value:super::MaybeMissing<super::Unknown>){self.0.borrow_mut().f_peerDependencies=value;}
}

struct D_VersionFacts {
    identity: std::rc::Rc<()>,
    f_manifest: crate::public_types::port_versions_8775ea9e74ea::N_VersionFacts_0,
    f_bundle: bool,
    f_deprecated: super::MaybeMissing<crate::wire::WireText>,
}
#[derive(Clone)] pub struct T_VersionFacts(std::rc::Rc<std::cell::RefCell<D_VersionFacts>>);
impl T_VersionFacts {
    pub fn new(f_manifest: crate::public_types::port_versions_8775ea9e74ea::N_VersionFacts_0, f_bundle: bool, f_deprecated: super::MaybeMissing<crate::wire::WireText>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_VersionFacts{identity: std::rc::Rc::new(()), f_manifest, f_bundle, f_deprecated})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_manifest(&self)->crate::public_types::port_versions_8775ea9e74ea::N_VersionFacts_0{self.0.borrow().f_manifest.clone()}
    pub fn f_bundle(&self)->bool{self.0.borrow().f_bundle.clone()}
    pub fn f_deprecated(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_deprecated.clone()}
}


#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct B_N_Packument_0 {
    identity: std::rc::Rc<()>,
    f_latest: super::MaybeMissing<super::Unknown>,
}
#[derive(Clone)] pub struct N_Packument_0(std::rc::Rc<std::cell::RefCell<B_N_Packument_0>>);
impl N_Packument_0 {
    pub fn new(f_latest: super::MaybeMissing<super::Unknown>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_Packument_0{identity: std::rc::Rc::new(()), f_latest})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_latest(&self)->super::MaybeMissing<super::Unknown>{self.0.borrow().f_latest.clone()}
}

struct B_N_Packument_2 {
    identity: std::rc::Rc<()>,
    f_tarball: super::MaybeMissing<super::Unknown>,
    f_integrity: super::MaybeMissing<super::Unknown>,
}
#[derive(Clone)] pub struct N_Packument_2(std::rc::Rc<std::cell::RefCell<B_N_Packument_2>>);
impl N_Packument_2 {
    pub fn new(f_tarball: super::MaybeMissing<super::Unknown>, f_integrity: super::MaybeMissing<super::Unknown>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_Packument_2{identity: std::rc::Rc::new(()), f_tarball, f_integrity})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_tarball(&self)->super::MaybeMissing<super::Unknown>{self.0.borrow().f_tarball.clone()}
    pub fn f_integrity(&self)->super::MaybeMissing<super::Unknown>{self.0.borrow().f_integrity.clone()}
}

struct B_N_Packument_1 {
    base: crate::public_types::port_packages_21a8ad309533::T_Manifest,
    f_dist: super::MaybeMissing<crate::public_types::port_fetchers_872f4ea69c51::N_Packument_2>,
}
#[derive(Clone)] pub struct N_Packument_1(std::rc::Rc<std::cell::RefCell<B_N_Packument_1>>);
impl N_Packument_1 {
    pub fn new(f_name: super::MaybeMissing<super::Unknown>, f_version: super::MaybeMissing<super::Unknown>, f_description: super::MaybeMissing<super::Unknown>, f_icon: super::MaybeMissing<super::Unknown>, f_author: super::MaybeMissing<super::Unknown>, f_homepage: super::MaybeMissing<super::Unknown>, f_repository: super::MaybeMissing<super::Unknown>, f_keywords: super::MaybeMissing<super::Unknown>, f_deprecated: super::MaybeMissing<super::Unknown>, f_private: super::MaybeMissing<super::Unknown>, f_workspaces: super::MaybeMissing<super::Unknown>, f_exports: super::MaybeMissing<super::Unknown>, f_engines: super::MaybeMissing<super::Unknown>, f_peerDependencies: super::MaybeMissing<super::Unknown>, f_dsh: super::MaybeMissing<crate::public_types::port_packages_21a8ad309533::N_Manifest_0>, f_dist: super::MaybeMissing<crate::public_types::port_fetchers_872f4ea69c51::N_Packument_2>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_Packument_1{base: <crate::public_types::port_packages_21a8ad309533::T_Manifest>::new(f_name, f_version, f_description, f_icon, f_author, f_homepage, f_repository, f_keywords, f_deprecated, f_private, f_workspaces, f_exports, f_engines, f_peerDependencies, f_dsh), f_dist})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}
    pub fn as_base(&self)->crate::public_types::port_packages_21a8ad309533::T_Manifest { self.0.borrow().base.clone() }
    pub fn object_identity(&self)->std::rc::Rc<()> { self.as_base().object_identity() }
    pub fn f_name(&self)->super::MaybeMissing<super::Unknown>{self.as_base().f_name()}
    pub fn f_version(&self)->super::MaybeMissing<super::Unknown>{self.as_base().f_version()}
    pub fn f_description(&self)->super::MaybeMissing<super::Unknown>{self.as_base().f_description()}
    pub fn f_icon(&self)->super::MaybeMissing<super::Unknown>{self.as_base().f_icon()}
    pub fn f_author(&self)->super::MaybeMissing<super::Unknown>{self.as_base().f_author()}
    pub fn f_homepage(&self)->super::MaybeMissing<super::Unknown>{self.as_base().f_homepage()}
    pub fn f_repository(&self)->super::MaybeMissing<super::Unknown>{self.as_base().f_repository()}
    pub fn f_keywords(&self)->super::MaybeMissing<super::Unknown>{self.as_base().f_keywords()}
    pub fn f_deprecated(&self)->super::MaybeMissing<super::Unknown>{self.as_base().f_deprecated()}
    pub fn f_private(&self)->super::MaybeMissing<super::Unknown>{self.as_base().f_private()}
    pub fn f_workspaces(&self)->super::MaybeMissing<super::Unknown>{self.as_base().f_workspaces()}
    pub fn f_exports(&self)->super::MaybeMissing<super::Unknown>{self.as_base().f_exports()}
    pub fn f_engines(&self)->super::MaybeMissing<super::Unknown>{self.as_base().f_engines()}
    pub fn f_peerDependencies(&self)->super::MaybeMissing<super::Unknown>{self.as_base().f_peerDependencies()}
    pub fn f_dsh(&self)->super::MaybeMissing<crate::public_types::port_packages_21a8ad309533::N_Manifest_0>{self.as_base().f_dsh()}
    pub fn f_dist(&self)->super::MaybeMissing<crate::public_types::port_fetchers_872f4ea69c51::N_Packument_2>{self.0.borrow().f_dist.clone()}
}

struct D_Packument {
    identity: std::rc::Rc<()>,
    f_u_646973742d74616773: super::MaybeMissing<crate::public_types::port_fetchers_872f4ea69c51::N_Packument_0>,
    f_time: super::MaybeMissing<super::ReadonlyDictionary<super::Unknown>>,
    f_versions: super::MaybeMissing<super::ReadonlyDictionary<crate::public_types::port_fetchers_872f4ea69c51::N_Packument_1>>,
}
#[derive(Clone)] pub struct T_Packument(std::rc::Rc<std::cell::RefCell<D_Packument>>);
impl T_Packument {
    pub fn new(f_u_646973742d74616773: super::MaybeMissing<crate::public_types::port_fetchers_872f4ea69c51::N_Packument_0>, f_time: super::MaybeMissing<super::ReadonlyDictionary<super::Unknown>>, f_versions: super::MaybeMissing<super::ReadonlyDictionary<crate::public_types::port_fetchers_872f4ea69c51::N_Packument_1>>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_Packument{identity: std::rc::Rc::new(()), f_u_646973742d74616773, f_time, f_versions})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_u_646973742d74616773(&self)->super::MaybeMissing<crate::public_types::port_fetchers_872f4ea69c51::N_Packument_0>{self.0.borrow().f_u_646973742d74616773.clone()}
    pub fn f_time(&self)->super::MaybeMissing<super::ReadonlyDictionary<super::Unknown>>{self.0.borrow().f_time.clone()}
    pub fn f_versions(&self)->super::MaybeMissing<super::ReadonlyDictionary<crate::public_types::port_fetchers_872f4ea69c51::N_Packument_1>>{self.0.borrow().f_versions.clone()}
}

struct D_FetchLimits {
    identity: std::rc::Rc<()>,
    f_timeoutMs: f64,
    f_maxTarballBytes: f64,
}
#[derive(Clone)] pub struct T_FetchLimits(std::rc::Rc<std::cell::RefCell<D_FetchLimits>>);
impl T_FetchLimits {
    pub fn new(f_timeoutMs: f64, f_maxTarballBytes: f64)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_FetchLimits{identity: std::rc::Rc::new(()), f_timeoutMs, f_maxTarballBytes})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_timeoutMs(&self)->f64{self.0.borrow().f_timeoutMs.clone()}
    pub fn f_maxTarballBytes(&self)->f64{self.0.borrow().f_maxTarballBytes.clone()}
}
pub struct F_FetchLimits {
    f_timeoutMs: f64,
    f_maxTarballBytes: f64,
}
impl F_FetchLimits {
    pub fn new(f_timeoutMs: f64, f_maxTarballBytes: f64)->Self{Self{f_timeoutMs, f_maxTarballBytes}}
    pub fn f_timeoutMs(&self)->&f64{&self.f_timeoutMs}
    pub fn f_maxTarballBytes(&self)->&f64{&self.f_maxTarballBytes}
}

pub type T_GitTransports = super::ReadonlyArray<crate::wire::WireText>;


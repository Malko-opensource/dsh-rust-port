#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct B_N_Manifest_0 {
    identity: std::rc::Rc<()>,
    f_bundle: super::MaybeMissing<super::Unknown>,
}
#[derive(Clone)] pub struct N_Manifest_0(std::rc::Rc<std::cell::RefCell<B_N_Manifest_0>>);
impl N_Manifest_0 {
    pub fn new(f_bundle: super::MaybeMissing<super::Unknown>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_Manifest_0{identity: std::rc::Rc::new(()), f_bundle})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_bundle(&self)->super::MaybeMissing<super::Unknown>{self.0.borrow().f_bundle.clone()}
}

struct D_Manifest {
    identity: std::rc::Rc<()>,
    f_name: super::MaybeMissing<super::Unknown>,
    f_version: super::MaybeMissing<super::Unknown>,
    f_description: super::MaybeMissing<super::Unknown>,
    f_icon: super::MaybeMissing<super::Unknown>,
    f_author: super::MaybeMissing<super::Unknown>,
    f_homepage: super::MaybeMissing<super::Unknown>,
    f_repository: super::MaybeMissing<super::Unknown>,
    f_keywords: super::MaybeMissing<super::Unknown>,
    f_deprecated: super::MaybeMissing<super::Unknown>,
    f_private: super::MaybeMissing<super::Unknown>,
    f_workspaces: super::MaybeMissing<super::Unknown>,
    f_exports: super::MaybeMissing<super::Unknown>,
    f_engines: super::MaybeMissing<super::Unknown>,
    f_peerDependencies: super::MaybeMissing<super::Unknown>,
    f_dsh: super::MaybeMissing<crate::public_types::port_packages_21a8ad309533::N_Manifest_0>,
}
#[derive(Clone)] pub struct T_Manifest(std::rc::Rc<std::cell::RefCell<D_Manifest>>);
impl T_Manifest {
    pub fn new(f_name: super::MaybeMissing<super::Unknown>, f_version: super::MaybeMissing<super::Unknown>, f_description: super::MaybeMissing<super::Unknown>, f_icon: super::MaybeMissing<super::Unknown>, f_author: super::MaybeMissing<super::Unknown>, f_homepage: super::MaybeMissing<super::Unknown>, f_repository: super::MaybeMissing<super::Unknown>, f_keywords: super::MaybeMissing<super::Unknown>, f_deprecated: super::MaybeMissing<super::Unknown>, f_private: super::MaybeMissing<super::Unknown>, f_workspaces: super::MaybeMissing<super::Unknown>, f_exports: super::MaybeMissing<super::Unknown>, f_engines: super::MaybeMissing<super::Unknown>, f_peerDependencies: super::MaybeMissing<super::Unknown>, f_dsh: super::MaybeMissing<crate::public_types::port_packages_21a8ad309533::N_Manifest_0>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_Manifest{identity: std::rc::Rc::new(()), f_name, f_version, f_description, f_icon, f_author, f_homepage, f_repository, f_keywords, f_deprecated, f_private, f_workspaces, f_exports, f_engines, f_peerDependencies, f_dsh})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_name(&self)->super::MaybeMissing<super::Unknown>{self.0.borrow().f_name.clone()}
    pub fn f_version(&self)->super::MaybeMissing<super::Unknown>{self.0.borrow().f_version.clone()}
    pub fn f_description(&self)->super::MaybeMissing<super::Unknown>{self.0.borrow().f_description.clone()}
    pub fn f_icon(&self)->super::MaybeMissing<super::Unknown>{self.0.borrow().f_icon.clone()}
    pub fn f_author(&self)->super::MaybeMissing<super::Unknown>{self.0.borrow().f_author.clone()}
    pub fn f_homepage(&self)->super::MaybeMissing<super::Unknown>{self.0.borrow().f_homepage.clone()}
    pub fn f_repository(&self)->super::MaybeMissing<super::Unknown>{self.0.borrow().f_repository.clone()}
    pub fn f_keywords(&self)->super::MaybeMissing<super::Unknown>{self.0.borrow().f_keywords.clone()}
    pub fn f_deprecated(&self)->super::MaybeMissing<super::Unknown>{self.0.borrow().f_deprecated.clone()}
    pub fn f_private(&self)->super::MaybeMissing<super::Unknown>{self.0.borrow().f_private.clone()}
    pub fn f_workspaces(&self)->super::MaybeMissing<super::Unknown>{self.0.borrow().f_workspaces.clone()}
    pub fn f_exports(&self)->super::MaybeMissing<super::Unknown>{self.0.borrow().f_exports.clone()}
    pub fn f_engines(&self)->super::MaybeMissing<super::Unknown>{self.0.borrow().f_engines.clone()}
    pub fn f_peerDependencies(&self)->super::MaybeMissing<super::Unknown>{self.0.borrow().f_peerDependencies.clone()}
    pub fn f_dsh(&self)->super::MaybeMissing<crate::public_types::port_packages_21a8ad309533::N_Manifest_0>{self.0.borrow().f_dsh.clone()}
}


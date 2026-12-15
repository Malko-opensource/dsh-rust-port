#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_Config {
    identity: std::rc::Rc<()>,
    f_indexes: super::Reader<super::M_get, super::FrozenArray<crate::wire::WireText>>,
    f_fetchTimeoutMs: f64,
    f_maxBytes: f64,
    f_cacheTtlMs: f64,
    f_detailMaxBytes: f64,
    f_detailImageMaxBytes: f64,
    f_detailRepositoryMaxBytes: f64,
    f_detailCacheMaxBytes: f64,
    f_detailCacheDir: super::MaybeMissing<crate::wire::WireText>,
    f_detailGitTimeoutMs: f64,
    f_detailNpmFileSources: super::NativeArray<crate::contracts::port_types_5f2a772aae2a::T_NpmFileSource>,
    f_detailGitlabHosts: super::NativeArray<crate::wire::WireText>,
}
#[derive(Clone)] pub struct T_Config(std::rc::Rc<std::cell::RefCell<D_Config>>);
impl T_Config {
    pub fn new(f_indexes: super::Reader<super::M_get, super::FrozenArray<crate::wire::WireText>>, f_fetchTimeoutMs: f64, f_maxBytes: f64, f_cacheTtlMs: f64, f_detailMaxBytes: f64, f_detailImageMaxBytes: f64, f_detailRepositoryMaxBytes: f64, f_detailCacheMaxBytes: f64, f_detailCacheDir: super::MaybeMissing<crate::wire::WireText>, f_detailGitTimeoutMs: f64, f_detailNpmFileSources: super::NativeArray<crate::contracts::port_types_5f2a772aae2a::T_NpmFileSource>, f_detailGitlabHosts: super::NativeArray<crate::wire::WireText>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_Config{identity: std::rc::Rc::new(()), f_indexes, f_fetchTimeoutMs, f_maxBytes, f_cacheTtlMs, f_detailMaxBytes, f_detailImageMaxBytes, f_detailRepositoryMaxBytes, f_detailCacheMaxBytes, f_detailCacheDir, f_detailGitTimeoutMs, f_detailNpmFileSources, f_detailGitlabHosts})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_indexes(&self)->super::Reader<super::M_get, super::FrozenArray<crate::wire::WireText>>{self.0.borrow().f_indexes.clone()}
    pub fn set_f_indexes(&self,value:super::Reader<super::M_get, super::FrozenArray<crate::wire::WireText>>){self.0.borrow_mut().f_indexes=value;}
    pub fn f_fetchTimeoutMs(&self)->f64{self.0.borrow().f_fetchTimeoutMs.clone()}
    pub fn set_f_fetchTimeoutMs(&self,value:f64){self.0.borrow_mut().f_fetchTimeoutMs=value;}
    pub fn f_maxBytes(&self)->f64{self.0.borrow().f_maxBytes.clone()}
    pub fn set_f_maxBytes(&self,value:f64){self.0.borrow_mut().f_maxBytes=value;}
    pub fn f_cacheTtlMs(&self)->f64{self.0.borrow().f_cacheTtlMs.clone()}
    pub fn set_f_cacheTtlMs(&self,value:f64){self.0.borrow_mut().f_cacheTtlMs=value;}
    pub fn f_detailMaxBytes(&self)->f64{self.0.borrow().f_detailMaxBytes.clone()}
    pub fn set_f_detailMaxBytes(&self,value:f64){self.0.borrow_mut().f_detailMaxBytes=value;}
    pub fn f_detailImageMaxBytes(&self)->f64{self.0.borrow().f_detailImageMaxBytes.clone()}
    pub fn set_f_detailImageMaxBytes(&self,value:f64){self.0.borrow_mut().f_detailImageMaxBytes=value;}
    pub fn f_detailRepositoryMaxBytes(&self)->f64{self.0.borrow().f_detailRepositoryMaxBytes.clone()}
    pub fn set_f_detailRepositoryMaxBytes(&self,value:f64){self.0.borrow_mut().f_detailRepositoryMaxBytes=value;}
    pub fn f_detailCacheMaxBytes(&self)->f64{self.0.borrow().f_detailCacheMaxBytes.clone()}
    pub fn set_f_detailCacheMaxBytes(&self,value:f64){self.0.borrow_mut().f_detailCacheMaxBytes=value;}
    pub fn f_detailCacheDir(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_detailCacheDir.clone()}
    pub fn set_f_detailCacheDir(&self,value:super::MaybeMissing<crate::wire::WireText>){self.0.borrow_mut().f_detailCacheDir=value;}
    pub fn f_detailGitTimeoutMs(&self)->f64{self.0.borrow().f_detailGitTimeoutMs.clone()}
    pub fn set_f_detailGitTimeoutMs(&self,value:f64){self.0.borrow_mut().f_detailGitTimeoutMs=value;}
    pub fn f_detailNpmFileSources(&self)->super::NativeArray<crate::contracts::port_types_5f2a772aae2a::T_NpmFileSource>{self.0.borrow().f_detailNpmFileSources.clone()}
    pub fn set_f_detailNpmFileSources(&self,value:super::NativeArray<crate::contracts::port_types_5f2a772aae2a::T_NpmFileSource>){self.0.borrow_mut().f_detailNpmFileSources=value;}
    pub fn f_detailGitlabHosts(&self)->super::NativeArray<crate::wire::WireText>{self.0.borrow().f_detailGitlabHosts.clone()}
    pub fn set_f_detailGitlabHosts(&self,value:super::NativeArray<crate::wire::WireText>){self.0.borrow_mut().f_detailGitlabHosts=value;}
}


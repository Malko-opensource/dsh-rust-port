#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_WebBootGraph {
    identity: std::rc::Rc<()>,
    f_rev: crate::wire::WireText,
    f_release: super::MaybeMissing<crate::public_types::port_manifest_5b0b22d74ad6::T_WebBootRelease>,
    f_entries: super::NativeArray<crate::public_types::port_manifest_5b0b22d74ad6::T_WebBootEntry>,
    f_batches: super::NativeArray<crate::public_types::port_manifest_5b0b22d74ad6::T_WebBootBatch>,
}
#[derive(Clone)] pub struct T_WebBootGraph(std::rc::Rc<std::cell::RefCell<D_WebBootGraph>>);
impl T_WebBootGraph {
    pub fn new(f_rev: crate::wire::WireText, f_release: super::MaybeMissing<crate::public_types::port_manifest_5b0b22d74ad6::T_WebBootRelease>, f_entries: super::NativeArray<crate::public_types::port_manifest_5b0b22d74ad6::T_WebBootEntry>, f_batches: super::NativeArray<crate::public_types::port_manifest_5b0b22d74ad6::T_WebBootBatch>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_WebBootGraph{identity: std::rc::Rc::new(()), f_rev, f_release, f_entries, f_batches})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_rev(&self)->crate::wire::WireText{self.0.borrow().f_rev.clone()}
    pub fn set_f_rev(&self,value:crate::wire::WireText){self.0.borrow_mut().f_rev=value;}
    pub fn f_release(&self)->super::MaybeMissing<crate::public_types::port_manifest_5b0b22d74ad6::T_WebBootRelease>{self.0.borrow().f_release.clone()}
    pub fn set_f_release(&self,value:super::MaybeMissing<crate::public_types::port_manifest_5b0b22d74ad6::T_WebBootRelease>){self.0.borrow_mut().f_release=value;}
    pub fn f_entries(&self)->super::NativeArray<crate::public_types::port_manifest_5b0b22d74ad6::T_WebBootEntry>{self.0.borrow().f_entries.clone()}
    pub fn set_f_entries(&self,value:super::NativeArray<crate::public_types::port_manifest_5b0b22d74ad6::T_WebBootEntry>){self.0.borrow_mut().f_entries=value;}
    pub fn f_batches(&self)->super::NativeArray<crate::public_types::port_manifest_5b0b22d74ad6::T_WebBootBatch>{self.0.borrow().f_batches.clone()}
    pub fn set_f_batches(&self,value:super::NativeArray<crate::public_types::port_manifest_5b0b22d74ad6::T_WebBootBatch>){self.0.borrow_mut().f_batches=value;}
}

struct D_WebBootRelease {
    identity: std::rc::Rc<()>,
    f_version: crate::wire::WireText,
    f_commit: super::MaybeMissing<crate::wire::WireText>,
}
#[derive(Clone)] pub struct T_WebBootRelease(std::rc::Rc<std::cell::RefCell<D_WebBootRelease>>);
impl T_WebBootRelease {
    pub fn new(f_version: crate::wire::WireText, f_commit: super::MaybeMissing<crate::wire::WireText>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_WebBootRelease{identity: std::rc::Rc::new(()), f_version, f_commit})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_version(&self)->crate::wire::WireText{self.0.borrow().f_version.clone()}
    pub fn set_f_version(&self,value:crate::wire::WireText){self.0.borrow_mut().f_version=value;}
    pub fn f_commit(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_commit.clone()}
    pub fn set_f_commit(&self,value:super::MaybeMissing<crate::wire::WireText>){self.0.borrow_mut().f_commit=value;}
}
pub struct F_WebBootRelease {
    f_version: crate::wire::WireText,
    f_commit: super::MaybeMissing<crate::wire::WireText>,
}
impl F_WebBootRelease {
    pub fn new(f_version: crate::wire::WireText, f_commit: super::MaybeMissing<crate::wire::WireText>)->Self{Self{f_version, f_commit}}
    pub fn f_version(&self)->&crate::wire::WireText{&self.f_version}
    pub fn f_commit(&self)->&super::MaybeMissing<crate::wire::WireText>{&self.f_commit}
}

struct D_WebBootEntry {
    identity: std::rc::Rc<()>,
    f_id: crate::wire::WireText,
    f_url: crate::wire::WireText,
    f_rev: crate::wire::WireText,
    f_inject: super::MaybeMissing<super::NativeArray<crate::wire::WireText>>,
    f_immediately: super::MaybeMissing<bool>,
    f_external: super::MaybeMissing<super::NativeArray<crate::wire::WireText>>,
    f_config: super::MaybeMissing<crate::public_types::port_types_925bb96cb1df::T_SyncedConfigValues>,
    f_isolation: super::MaybeMissing<crate::public_types::port_manifest_5b0b22d74ad6::T_ClientIsolation>,
}
#[derive(Clone)] pub struct T_WebBootEntry(std::rc::Rc<std::cell::RefCell<D_WebBootEntry>>);
impl T_WebBootEntry {
    pub fn new(f_id: crate::wire::WireText, f_url: crate::wire::WireText, f_rev: crate::wire::WireText, f_inject: super::MaybeMissing<super::NativeArray<crate::wire::WireText>>, f_immediately: super::MaybeMissing<bool>, f_external: super::MaybeMissing<super::NativeArray<crate::wire::WireText>>, f_config: super::MaybeMissing<crate::public_types::port_types_925bb96cb1df::T_SyncedConfigValues>, f_isolation: super::MaybeMissing<crate::public_types::port_manifest_5b0b22d74ad6::T_ClientIsolation>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_WebBootEntry{identity: std::rc::Rc::new(()), f_id, f_url, f_rev, f_inject, f_immediately, f_external, f_config, f_isolation})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_id(&self)->crate::wire::WireText{self.0.borrow().f_id.clone()}
    pub fn set_f_id(&self,value:crate::wire::WireText){self.0.borrow_mut().f_id=value;}
    pub fn f_url(&self)->crate::wire::WireText{self.0.borrow().f_url.clone()}
    pub fn set_f_url(&self,value:crate::wire::WireText){self.0.borrow_mut().f_url=value;}
    pub fn f_rev(&self)->crate::wire::WireText{self.0.borrow().f_rev.clone()}
    pub fn set_f_rev(&self,value:crate::wire::WireText){self.0.borrow_mut().f_rev=value;}
    pub fn f_inject(&self)->super::MaybeMissing<super::NativeArray<crate::wire::WireText>>{self.0.borrow().f_inject.clone()}
    pub fn set_f_inject(&self,value:super::MaybeMissing<super::NativeArray<crate::wire::WireText>>){self.0.borrow_mut().f_inject=value;}
    pub fn f_immediately(&self)->super::MaybeMissing<bool>{self.0.borrow().f_immediately.clone()}
    pub fn set_f_immediately(&self,value:super::MaybeMissing<bool>){self.0.borrow_mut().f_immediately=value;}
    pub fn f_external(&self)->super::MaybeMissing<super::NativeArray<crate::wire::WireText>>{self.0.borrow().f_external.clone()}
    pub fn set_f_external(&self,value:super::MaybeMissing<super::NativeArray<crate::wire::WireText>>){self.0.borrow_mut().f_external=value;}
    pub fn f_config(&self)->super::MaybeMissing<crate::public_types::port_types_925bb96cb1df::T_SyncedConfigValues>{self.0.borrow().f_config.clone()}
    pub fn set_f_config(&self,value:super::MaybeMissing<crate::public_types::port_types_925bb96cb1df::T_SyncedConfigValues>){self.0.borrow_mut().f_config=value;}
    pub fn f_isolation(&self)->super::MaybeMissing<crate::public_types::port_manifest_5b0b22d74ad6::T_ClientIsolation>{self.0.borrow().f_isolation.clone()}
    pub fn set_f_isolation(&self,value:super::MaybeMissing<crate::public_types::port_manifest_5b0b22d74ad6::T_ClientIsolation>){self.0.borrow_mut().f_isolation=value;}
}

pub type T_ClientIsolation = crate::public_types::S_be772b96bdf1a59e00d824160e3b2e91e0369e85be3e909ae0ce4ce83e3d07df;

struct D_WebBootBatch {
    identity: std::rc::Rc<()>,
    f_phase: crate::public_types::port_manifest_5b0b22d74ad6::T_WebBootBatchPhase,
    f_url: crate::wire::WireText,
    f_rev: crate::wire::WireText,
    f_entries: super::NativeArray<crate::wire::WireText>,
}
#[derive(Clone)] pub struct T_WebBootBatch(std::rc::Rc<std::cell::RefCell<D_WebBootBatch>>);
impl T_WebBootBatch {
    pub fn new(f_phase: crate::public_types::port_manifest_5b0b22d74ad6::T_WebBootBatchPhase, f_url: crate::wire::WireText, f_rev: crate::wire::WireText, f_entries: super::NativeArray<crate::wire::WireText>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_WebBootBatch{identity: std::rc::Rc::new(()), f_phase, f_url, f_rev, f_entries})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_phase(&self)->crate::public_types::port_manifest_5b0b22d74ad6::T_WebBootBatchPhase{self.0.borrow().f_phase.clone()}
    pub fn set_f_phase(&self,value:crate::public_types::port_manifest_5b0b22d74ad6::T_WebBootBatchPhase){self.0.borrow_mut().f_phase=value;}
    pub fn f_url(&self)->crate::wire::WireText{self.0.borrow().f_url.clone()}
    pub fn set_f_url(&self,value:crate::wire::WireText){self.0.borrow_mut().f_url=value;}
    pub fn f_rev(&self)->crate::wire::WireText{self.0.borrow().f_rev.clone()}
    pub fn set_f_rev(&self,value:crate::wire::WireText){self.0.borrow_mut().f_rev=value;}
    pub fn f_entries(&self)->super::NativeArray<crate::wire::WireText>{self.0.borrow().f_entries.clone()}
    pub fn set_f_entries(&self,value:super::NativeArray<crate::wire::WireText>){self.0.borrow_mut().f_entries=value;}
}
pub struct F_WebBootBatch {
    f_phase: crate::public_types::port_manifest_5b0b22d74ad6::T_WebBootBatchPhase,
    f_url: crate::wire::WireText,
    f_rev: crate::wire::WireText,
    f_entries: super::FrozenArray<crate::wire::WireText>,
}
impl F_WebBootBatch {
    pub fn new(f_phase: crate::public_types::port_manifest_5b0b22d74ad6::T_WebBootBatchPhase, f_url: crate::wire::WireText, f_rev: crate::wire::WireText, f_entries: super::FrozenArray<crate::wire::WireText>)->Self{Self{f_phase, f_url, f_rev, f_entries}}
    pub fn f_phase(&self)->&crate::public_types::port_manifest_5b0b22d74ad6::T_WebBootBatchPhase{&self.f_phase}
    pub fn f_url(&self)->&crate::wire::WireText{&self.f_url}
    pub fn f_rev(&self)->&crate::wire::WireText{&self.f_rev}
    pub fn f_entries(&self)->&super::FrozenArray<crate::wire::WireText>{&self.f_entries}
}

pub type T_WebBootBatchPhase = crate::public_types::S_962b47e5574b82806ec011d6ce5774e0d2e7f2ff7fc0d0beef6cef1ad5ced974;


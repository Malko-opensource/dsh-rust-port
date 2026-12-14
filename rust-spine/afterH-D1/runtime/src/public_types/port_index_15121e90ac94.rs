#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_Config {
    identity: std::rc::Rc<()>,
    f_glabCommand: super::MaybeMissing<crate::wire::WireText>,
    f_hosts: super::Reader<super::M_get, super::FrozenArray<crate::wire::WireText>>,
    f_timeoutMs: super::MaybeMissing<f64>,
    f_maxOutputBytes: super::MaybeMissing<f64>,
    f_maxReviewThreads: super::MaybeMissing<f64>,
    f_maxCommits: super::MaybeMissing<f64>,
    f_statusBatchSize: super::MaybeMissing<f64>,
    f_maxConcurrentRequests: super::MaybeMissing<f64>,
    f_maxCachedVersionBytes: super::MaybeMissing<f64>,
}
#[derive(Clone)] pub struct T_Config(std::rc::Rc<std::cell::RefCell<D_Config>>);
impl T_Config {
    pub fn new(f_glabCommand: super::MaybeMissing<crate::wire::WireText>, f_hosts: super::Reader<super::M_get, super::FrozenArray<crate::wire::WireText>>, f_timeoutMs: super::MaybeMissing<f64>, f_maxOutputBytes: super::MaybeMissing<f64>, f_maxReviewThreads: super::MaybeMissing<f64>, f_maxCommits: super::MaybeMissing<f64>, f_statusBatchSize: super::MaybeMissing<f64>, f_maxConcurrentRequests: super::MaybeMissing<f64>, f_maxCachedVersionBytes: super::MaybeMissing<f64>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_Config{identity: std::rc::Rc::new(()), f_glabCommand, f_hosts, f_timeoutMs, f_maxOutputBytes, f_maxReviewThreads, f_maxCommits, f_statusBatchSize, f_maxConcurrentRequests, f_maxCachedVersionBytes})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_glabCommand(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_glabCommand.clone()}
    pub fn set_f_glabCommand(&self,value:super::MaybeMissing<crate::wire::WireText>){self.0.borrow_mut().f_glabCommand=value;}
    pub fn f_hosts(&self)->super::Reader<super::M_get, super::FrozenArray<crate::wire::WireText>>{self.0.borrow().f_hosts.clone()}
    pub fn set_f_hosts(&self,value:super::Reader<super::M_get, super::FrozenArray<crate::wire::WireText>>){self.0.borrow_mut().f_hosts=value;}
    pub fn f_timeoutMs(&self)->super::MaybeMissing<f64>{self.0.borrow().f_timeoutMs.clone()}
    pub fn set_f_timeoutMs(&self,value:super::MaybeMissing<f64>){self.0.borrow_mut().f_timeoutMs=value;}
    pub fn f_maxOutputBytes(&self)->super::MaybeMissing<f64>{self.0.borrow().f_maxOutputBytes.clone()}
    pub fn set_f_maxOutputBytes(&self,value:super::MaybeMissing<f64>){self.0.borrow_mut().f_maxOutputBytes=value;}
    pub fn f_maxReviewThreads(&self)->super::MaybeMissing<f64>{self.0.borrow().f_maxReviewThreads.clone()}
    pub fn set_f_maxReviewThreads(&self,value:super::MaybeMissing<f64>){self.0.borrow_mut().f_maxReviewThreads=value;}
    pub fn f_maxCommits(&self)->super::MaybeMissing<f64>{self.0.borrow().f_maxCommits.clone()}
    pub fn set_f_maxCommits(&self,value:super::MaybeMissing<f64>){self.0.borrow_mut().f_maxCommits=value;}
    pub fn f_statusBatchSize(&self)->super::MaybeMissing<f64>{self.0.borrow().f_statusBatchSize.clone()}
    pub fn set_f_statusBatchSize(&self,value:super::MaybeMissing<f64>){self.0.borrow_mut().f_statusBatchSize=value;}
    pub fn f_maxConcurrentRequests(&self)->super::MaybeMissing<f64>{self.0.borrow().f_maxConcurrentRequests.clone()}
    pub fn set_f_maxConcurrentRequests(&self,value:super::MaybeMissing<f64>){self.0.borrow_mut().f_maxConcurrentRequests=value;}
    pub fn f_maxCachedVersionBytes(&self)->super::MaybeMissing<f64>{self.0.borrow().f_maxCachedVersionBytes.clone()}
    pub fn set_f_maxCachedVersionBytes(&self,value:super::MaybeMissing<f64>){self.0.borrow_mut().f_maxCachedVersionBytes=value;}
}


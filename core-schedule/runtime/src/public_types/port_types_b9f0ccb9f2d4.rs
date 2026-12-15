#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_WorkerInit {
    identity: std::rc::Rc<()>,
    f_meta: crate::public_types::port_types_61db74d5a20e::T_WorkflowMeta,
    f_body: crate::wire::WireText,
    f_args: super::MaybeMissing<super::Unknown>,
    f_limits: crate::public_types::port_types_b9f0ccb9f2d4::T_WorkerLimits,
}
#[derive(Clone)] pub struct T_WorkerInit(std::rc::Rc<std::cell::RefCell<D_WorkerInit>>);
impl T_WorkerInit {
    pub fn new(f_meta: crate::public_types::port_types_61db74d5a20e::T_WorkflowMeta, f_body: crate::wire::WireText, f_args: super::MaybeMissing<super::Unknown>, f_limits: crate::public_types::port_types_b9f0ccb9f2d4::T_WorkerLimits)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_WorkerInit{identity: std::rc::Rc::new(()), f_meta, f_body, f_args, f_limits})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_meta(&self)->crate::public_types::port_types_61db74d5a20e::T_WorkflowMeta{self.0.borrow().f_meta.clone()}
    pub fn set_f_meta(&self,value:crate::public_types::port_types_61db74d5a20e::T_WorkflowMeta){self.0.borrow_mut().f_meta=value;}
    pub fn f_body(&self)->crate::wire::WireText{self.0.borrow().f_body.clone()}
    pub fn set_f_body(&self,value:crate::wire::WireText){self.0.borrow_mut().f_body=value;}
    pub fn f_args(&self)->super::MaybeMissing<super::Unknown>{self.0.borrow().f_args.clone()}
    pub fn set_f_args(&self,value:super::MaybeMissing<super::Unknown>){self.0.borrow_mut().f_args=value;}
    pub fn f_limits(&self)->crate::public_types::port_types_b9f0ccb9f2d4::T_WorkerLimits{self.0.borrow().f_limits.clone()}
    pub fn set_f_limits(&self,value:crate::public_types::port_types_b9f0ccb9f2d4::T_WorkerLimits){self.0.borrow_mut().f_limits=value;}
}

struct D_WorkerLimits {
    identity: std::rc::Rc<()>,
    f_maxConcurrentAgents: f64,
    f_maxTotalAgents: f64,
    f_maxItemsPerCall: f64,
    f_syncTimeoutMs: f64,
}
#[derive(Clone)] pub struct T_WorkerLimits(std::rc::Rc<std::cell::RefCell<D_WorkerLimits>>);
impl T_WorkerLimits {
    pub fn new(f_maxConcurrentAgents: f64, f_maxTotalAgents: f64, f_maxItemsPerCall: f64, f_syncTimeoutMs: f64)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_WorkerLimits{identity: std::rc::Rc::new(()), f_maxConcurrentAgents, f_maxTotalAgents, f_maxItemsPerCall, f_syncTimeoutMs})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_maxConcurrentAgents(&self)->f64{self.0.borrow().f_maxConcurrentAgents.clone()}
    pub fn set_f_maxConcurrentAgents(&self,value:f64){self.0.borrow_mut().f_maxConcurrentAgents=value;}
    pub fn f_maxTotalAgents(&self)->f64{self.0.borrow().f_maxTotalAgents.clone()}
    pub fn set_f_maxTotalAgents(&self,value:f64){self.0.borrow_mut().f_maxTotalAgents=value;}
    pub fn f_maxItemsPerCall(&self)->f64{self.0.borrow().f_maxItemsPerCall.clone()}
    pub fn set_f_maxItemsPerCall(&self,value:f64){self.0.borrow_mut().f_maxItemsPerCall=value;}
    pub fn f_syncTimeoutMs(&self)->f64{self.0.borrow().f_syncTimeoutMs.clone()}
    pub fn set_f_syncTimeoutMs(&self,value:f64){self.0.borrow_mut().f_syncTimeoutMs=value;}
}
pub struct F_WorkerLimits {
    f_maxConcurrentAgents: f64,
    f_maxTotalAgents: f64,
    f_maxItemsPerCall: f64,
    f_syncTimeoutMs: f64,
}
impl F_WorkerLimits {
    pub fn new(f_maxConcurrentAgents: f64, f_maxTotalAgents: f64, f_maxItemsPerCall: f64, f_syncTimeoutMs: f64)->Self{Self{f_maxConcurrentAgents, f_maxTotalAgents, f_maxItemsPerCall, f_syncTimeoutMs}}
    pub fn f_maxConcurrentAgents(&self)->&f64{&self.f_maxConcurrentAgents}
    pub fn f_maxTotalAgents(&self)->&f64{&self.f_maxTotalAgents}
    pub fn f_maxItemsPerCall(&self)->&f64{&self.f_maxItemsPerCall}
    pub fn f_syncTimeoutMs(&self)->&f64{&self.f_syncTimeoutMs}
}


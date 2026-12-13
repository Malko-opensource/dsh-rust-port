#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_FrameForwardingLimits {
    identity: std::rc::Rc<()>,
    f_maxFrames: f64,
    f_maxBytes: super::NativeCallable<super::Unknown, (), Vec<super::Unknown>, f64>,
    f_requestTimeoutMs: f64,
    f_maxPendingRequests: f64,
}
#[derive(Clone)] pub struct T_FrameForwardingLimits(std::rc::Rc<std::cell::RefCell<D_FrameForwardingLimits>>);
impl T_FrameForwardingLimits {
    pub fn new(f_maxFrames: f64, f_maxBytes: super::NativeCallable<super::Unknown, (), Vec<super::Unknown>, f64>, f_requestTimeoutMs: f64, f_maxPendingRequests: f64)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_FrameForwardingLimits{identity: std::rc::Rc::new(()), f_maxFrames, f_maxBytes, f_requestTimeoutMs, f_maxPendingRequests})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_maxFrames(&self)->f64{self.0.borrow().f_maxFrames.clone()}
    pub fn set_f_maxFrames(&self,value:f64){self.0.borrow_mut().f_maxFrames=value;}
    pub fn f_maxBytes(&self)->super::NativeCallable<super::Unknown, (), Vec<super::Unknown>, f64>{self.0.borrow().f_maxBytes.clone()}
    pub fn set_f_maxBytes(&self,value:super::NativeCallable<super::Unknown, (), Vec<super::Unknown>, f64>){self.0.borrow_mut().f_maxBytes=value;}
    pub fn f_requestTimeoutMs(&self)->f64{self.0.borrow().f_requestTimeoutMs.clone()}
    pub fn set_f_requestTimeoutMs(&self,value:f64){self.0.borrow_mut().f_requestTimeoutMs=value;}
    pub fn f_maxPendingRequests(&self)->f64{self.0.borrow().f_maxPendingRequests.clone()}
    pub fn set_f_maxPendingRequests(&self,value:f64){self.0.borrow_mut().f_maxPendingRequests=value;}
}


#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct B_N_LogicalProjectionResult_1<P_0: Clone> {
    identity: std::rc::Rc<()>,
    f_sessionId: crate::brands::port_types_22a48cfd3f08::T_SessionId,
    f_status: crate::public_types::S_ad1f6a1cad0a40ef361cad9758025e1674055f2798d345d99f8004e314ecaa14,
    f_value: P_0,
}
#[derive(Clone)] pub struct N_LogicalProjectionResult_1<P_0: Clone>(std::rc::Rc<std::cell::RefCell<B_N_LogicalProjectionResult_1<P_0>>>);
impl<P_0: Clone> N_LogicalProjectionResult_1<P_0> {
    pub fn new(f_sessionId: crate::brands::port_types_22a48cfd3f08::T_SessionId, f_status: crate::public_types::S_ad1f6a1cad0a40ef361cad9758025e1674055f2798d345d99f8004e314ecaa14, f_value: P_0)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_LogicalProjectionResult_1{identity: std::rc::Rc::new(()), f_sessionId, f_status, f_value})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_sessionId(&self)->crate::brands::port_types_22a48cfd3f08::T_SessionId{self.0.borrow().f_sessionId.clone()}
    pub fn set_f_sessionId(&self,value:crate::brands::port_types_22a48cfd3f08::T_SessionId){self.0.borrow_mut().f_sessionId=value;}
    pub fn f_status(&self)->crate::public_types::S_ad1f6a1cad0a40ef361cad9758025e1674055f2798d345d99f8004e314ecaa14{self.0.borrow().f_status.clone()}
    pub fn set_f_status(&self,value:crate::public_types::S_ad1f6a1cad0a40ef361cad9758025e1674055f2798d345d99f8004e314ecaa14){self.0.borrow_mut().f_status=value;}
    pub fn f_value(&self)->P_0{self.0.borrow().f_value.clone()}
    pub fn set_f_value(&self,value:P_0){self.0.borrow_mut().f_value=value;}
}

struct B_N_LogicalProjectionResult_2 {
    identity: std::rc::Rc<()>,
    f_sessionId: crate::brands::port_types_22a48cfd3f08::T_SessionId,
    f_status: crate::public_types::S_4d81e68418f14b77bf71a2399ffdd7799ef849dbf2366d526c7556a1971262f3,
    f_reason: super::Unknown,
}
#[derive(Clone)] pub struct N_LogicalProjectionResult_2(std::rc::Rc<std::cell::RefCell<B_N_LogicalProjectionResult_2>>);
impl N_LogicalProjectionResult_2 {
    pub fn new(f_sessionId: crate::brands::port_types_22a48cfd3f08::T_SessionId, f_status: crate::public_types::S_4d81e68418f14b77bf71a2399ffdd7799ef849dbf2366d526c7556a1971262f3, f_reason: super::Unknown)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_LogicalProjectionResult_2{identity: std::rc::Rc::new(()), f_sessionId, f_status, f_reason})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_sessionId(&self)->crate::brands::port_types_22a48cfd3f08::T_SessionId{self.0.borrow().f_sessionId.clone()}
    pub fn set_f_sessionId(&self,value:crate::brands::port_types_22a48cfd3f08::T_SessionId){self.0.borrow_mut().f_sessionId=value;}
    pub fn f_status(&self)->crate::public_types::S_4d81e68418f14b77bf71a2399ffdd7799ef849dbf2366d526c7556a1971262f3{self.0.borrow().f_status.clone()}
    pub fn set_f_status(&self,value:crate::public_types::S_4d81e68418f14b77bf71a2399ffdd7799ef849dbf2366d526c7556a1971262f3){self.0.borrow_mut().f_status=value;}
    pub fn f_reason(&self)->super::Unknown{self.0.borrow().f_reason.clone()}
    pub fn set_f_reason(&self,value:super::Unknown){self.0.borrow_mut().f_reason=value;}
}

#[derive(Clone)] pub enum U_LogicalProjectionResult_0<P_0: Clone> { V0(crate::public_types::port_corpus_b1f2a2023d87::N_LogicalProjectionResult_1<P_0>), V1(crate::public_types::port_corpus_b1f2a2023d87::N_LogicalProjectionResult_2) }

pub struct A_LogicalProjectionResult<P_0: Clone>(std::marker::PhantomData<fn()->(P_0,)>);
pub trait Y_LogicalProjectionResult { type Output; }
impl<P_0: Clone> Y_LogicalProjectionResult for A_LogicalProjectionResult<P_0> {type Output=crate::public_types::port_corpus_b1f2a2023d87::U_LogicalProjectionResult_0<P_0>;}
pub type T_LogicalProjectionResult<P_0> = <A_LogicalProjectionResult<P_0> as Y_LogicalProjectionResult>::Output;


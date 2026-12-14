#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct B_N_RecurrenceResult_1<P_0: Clone> {
    identity: std::rc::Rc<()>,
    f_kind: crate::public_types::S_6735f9ab2b1f5000e8b164db3e83c251ad881f843742f5d02003419f448dc5d1,
    f_rule: P_0,
}
#[derive(Clone)] pub struct N_RecurrenceResult_1<P_0: Clone>(std::rc::Rc<std::cell::RefCell<B_N_RecurrenceResult_1<P_0>>>);
impl<P_0: Clone> N_RecurrenceResult_1<P_0> {
    pub fn new(f_kind: crate::public_types::S_6735f9ab2b1f5000e8b164db3e83c251ad881f843742f5d02003419f448dc5d1, f_rule: P_0)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_RecurrenceResult_1{identity: std::rc::Rc::new(()), f_kind, f_rule})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_kind(&self)->crate::public_types::S_6735f9ab2b1f5000e8b164db3e83c251ad881f843742f5d02003419f448dc5d1{self.0.borrow().f_kind.clone()}
    pub fn f_rule(&self)->P_0{self.0.borrow().f_rule.clone()}
}

struct B_N_RecurrenceResult_2 {
    identity: std::rc::Rc<()>,
    f_kind: crate::public_types::S_4d81e68418f14b77bf71a2399ffdd7799ef849dbf2366d526c7556a1971262f3,
    f_reason: crate::contracts::port_recurrence_691908e01320::T_RecurrenceRejection,
    f_detail: crate::wire::WireText,
    f_cause: super::MaybeMissing<super::Unknown>,
}
#[derive(Clone)] pub struct N_RecurrenceResult_2(std::rc::Rc<std::cell::RefCell<B_N_RecurrenceResult_2>>);
impl N_RecurrenceResult_2 {
    pub fn new(f_kind: crate::public_types::S_4d81e68418f14b77bf71a2399ffdd7799ef849dbf2366d526c7556a1971262f3, f_reason: crate::contracts::port_recurrence_691908e01320::T_RecurrenceRejection, f_detail: crate::wire::WireText, f_cause: super::MaybeMissing<super::Unknown>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_RecurrenceResult_2{identity: std::rc::Rc::new(()), f_kind, f_reason, f_detail, f_cause})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_kind(&self)->crate::public_types::S_4d81e68418f14b77bf71a2399ffdd7799ef849dbf2366d526c7556a1971262f3{self.0.borrow().f_kind.clone()}
    pub fn f_reason(&self)->crate::contracts::port_recurrence_691908e01320::T_RecurrenceRejection{self.0.borrow().f_reason.clone()}
    pub fn f_detail(&self)->crate::wire::WireText{self.0.borrow().f_detail.clone()}
    pub fn f_cause(&self)->super::MaybeMissing<super::Unknown>{self.0.borrow().f_cause.clone()}
}

#[derive(Clone)] pub enum U_RecurrenceResult_0<P_0: Clone> { V0(crate::public_types::port_recurrence_691908e01320::N_RecurrenceResult_1<P_0>), V1(crate::public_types::port_recurrence_691908e01320::N_RecurrenceResult_2) }

pub struct A_RecurrenceResult<P_0: Clone>(std::marker::PhantomData<fn()->(P_0,)>);
pub trait Y_RecurrenceResult { type Output; }
impl<P_0: Clone> Y_RecurrenceResult for A_RecurrenceResult<P_0> {type Output=crate::public_types::port_recurrence_691908e01320::U_RecurrenceResult_0<P_0>;}
pub type T_RecurrenceResult<P_0> = <A_RecurrenceResult<P_0> as Y_RecurrenceResult>::Output;


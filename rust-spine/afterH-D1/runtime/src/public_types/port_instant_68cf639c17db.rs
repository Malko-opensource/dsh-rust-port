#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct B_N_TimeZoneResult_1 {
    identity: std::rc::Rc<()>,
    f_kind: crate::public_types::S_6735f9ab2b1f5000e8b164db3e83c251ad881f843742f5d02003419f448dc5d1,
    f_timeZone: crate::wire::WireText,
}
#[derive(Clone)] pub struct N_TimeZoneResult_1(std::rc::Rc<std::cell::RefCell<B_N_TimeZoneResult_1>>);
impl N_TimeZoneResult_1 {
    pub fn new(f_kind: crate::public_types::S_6735f9ab2b1f5000e8b164db3e83c251ad881f843742f5d02003419f448dc5d1, f_timeZone: crate::wire::WireText)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_TimeZoneResult_1{identity: std::rc::Rc::new(()), f_kind, f_timeZone})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_kind(&self)->crate::public_types::S_6735f9ab2b1f5000e8b164db3e83c251ad881f843742f5d02003419f448dc5d1{self.0.borrow().f_kind.clone()}
    pub fn f_timeZone(&self)->crate::wire::WireText{self.0.borrow().f_timeZone.clone()}
}
pub struct Z_N_TimeZoneResult_1 {
    f_kind: crate::public_types::S_6735f9ab2b1f5000e8b164db3e83c251ad881f843742f5d02003419f448dc5d1,
    f_timeZone: crate::wire::WireText,
}
impl Z_N_TimeZoneResult_1 {
    pub fn new(f_kind: crate::public_types::S_6735f9ab2b1f5000e8b164db3e83c251ad881f843742f5d02003419f448dc5d1, f_timeZone: crate::wire::WireText)->Self{Self{f_kind, f_timeZone}}
    pub fn f_kind(&self)->&crate::public_types::S_6735f9ab2b1f5000e8b164db3e83c251ad881f843742f5d02003419f448dc5d1{&self.f_kind}
    pub fn f_timeZone(&self)->&crate::wire::WireText{&self.f_timeZone}
}

struct B_N_TimeZoneResult_2 {
    identity: std::rc::Rc<()>,
    f_kind: crate::public_types::S_4d81e68418f14b77bf71a2399ffdd7799ef849dbf2366d526c7556a1971262f3,
    f_reason: crate::contracts::port_instant_68cf639c17db::T_TimeZoneRejection,
    f_cause: super::MaybeMissing<super::Unknown>,
}
#[derive(Clone)] pub struct N_TimeZoneResult_2(std::rc::Rc<std::cell::RefCell<B_N_TimeZoneResult_2>>);
impl N_TimeZoneResult_2 {
    pub fn new(f_kind: crate::public_types::S_4d81e68418f14b77bf71a2399ffdd7799ef849dbf2366d526c7556a1971262f3, f_reason: crate::contracts::port_instant_68cf639c17db::T_TimeZoneRejection, f_cause: super::MaybeMissing<super::Unknown>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_TimeZoneResult_2{identity: std::rc::Rc::new(()), f_kind, f_reason, f_cause})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_kind(&self)->crate::public_types::S_4d81e68418f14b77bf71a2399ffdd7799ef849dbf2366d526c7556a1971262f3{self.0.borrow().f_kind.clone()}
    pub fn f_reason(&self)->crate::contracts::port_instant_68cf639c17db::T_TimeZoneRejection{self.0.borrow().f_reason.clone()}
    pub fn f_cause(&self)->super::MaybeMissing<super::Unknown>{self.0.borrow().f_cause.clone()}
}

#[derive(Clone)] pub enum U_TimeZoneResult_0 { V0(crate::public_types::port_instant_68cf639c17db::N_TimeZoneResult_1), V1(crate::public_types::port_instant_68cf639c17db::N_TimeZoneResult_2) }

pub type T_TimeZoneResult = crate::public_types::port_instant_68cf639c17db::U_TimeZoneResult_0;


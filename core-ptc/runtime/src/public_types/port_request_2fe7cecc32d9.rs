#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct B_N_AttemptOutcome_1 {
    identity: std::rc::Rc<()>,
    f_kind: crate::public_types::S_3fe5850a7e2e9ae6b1f23c333f2ffbe21495fde945b6485d24fcf58169414f8b,
    f_text: crate::wire::WireText,
    f_durationMs: super::MaybeUndefined<f64>,
}
#[derive(Clone)] pub struct N_AttemptOutcome_1(std::rc::Rc<std::cell::RefCell<B_N_AttemptOutcome_1>>);
impl N_AttemptOutcome_1 {
    pub fn new(f_kind: crate::public_types::S_3fe5850a7e2e9ae6b1f23c333f2ffbe21495fde945b6485d24fcf58169414f8b, f_text: crate::wire::WireText, f_durationMs: super::MaybeUndefined<f64>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_AttemptOutcome_1{identity: std::rc::Rc::new(()), f_kind, f_text, f_durationMs})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_kind(&self)->crate::public_types::S_3fe5850a7e2e9ae6b1f23c333f2ffbe21495fde945b6485d24fcf58169414f8b{self.0.borrow().f_kind.clone()}
    pub fn f_text(&self)->crate::wire::WireText{self.0.borrow().f_text.clone()}
    pub fn f_durationMs(&self)->super::MaybeUndefined<f64>{self.0.borrow().f_durationMs.clone()}
}
pub struct Z_N_AttemptOutcome_1 {
    f_kind: crate::public_types::S_3fe5850a7e2e9ae6b1f23c333f2ffbe21495fde945b6485d24fcf58169414f8b,
    f_text: crate::wire::WireText,
    f_durationMs: super::MaybeUndefined<f64>,
}
impl Z_N_AttemptOutcome_1 {
    pub fn new(f_kind: crate::public_types::S_3fe5850a7e2e9ae6b1f23c333f2ffbe21495fde945b6485d24fcf58169414f8b, f_text: crate::wire::WireText, f_durationMs: super::MaybeUndefined<f64>)->Self{Self{f_kind, f_text, f_durationMs}}
    pub fn f_kind(&self)->&crate::public_types::S_3fe5850a7e2e9ae6b1f23c333f2ffbe21495fde945b6485d24fcf58169414f8b{&self.f_kind}
    pub fn f_text(&self)->&crate::wire::WireText{&self.f_text}
    pub fn f_durationMs(&self)->&super::MaybeUndefined<f64>{&self.f_durationMs}
}

struct B_N_AttemptOutcome_2 {
    identity: std::rc::Rc<()>,
    f_kind: crate::public_types::S_2aa7ada81c8d15fb8671e98e48efbd3012ac1f259b272d66c043ba41c34f105b,
    f_diagnostic: crate::wire::WireText,
}
#[derive(Clone)] pub struct N_AttemptOutcome_2(std::rc::Rc<std::cell::RefCell<B_N_AttemptOutcome_2>>);
impl N_AttemptOutcome_2 {
    pub fn new(f_kind: crate::public_types::S_2aa7ada81c8d15fb8671e98e48efbd3012ac1f259b272d66c043ba41c34f105b, f_diagnostic: crate::wire::WireText)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_AttemptOutcome_2{identity: std::rc::Rc::new(()), f_kind, f_diagnostic})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_kind(&self)->crate::public_types::S_2aa7ada81c8d15fb8671e98e48efbd3012ac1f259b272d66c043ba41c34f105b{self.0.borrow().f_kind.clone()}
    pub fn f_diagnostic(&self)->crate::wire::WireText{self.0.borrow().f_diagnostic.clone()}
}
pub struct Z_N_AttemptOutcome_2 {
    f_kind: crate::public_types::S_2aa7ada81c8d15fb8671e98e48efbd3012ac1f259b272d66c043ba41c34f105b,
    f_diagnostic: crate::wire::WireText,
}
impl Z_N_AttemptOutcome_2 {
    pub fn new(f_kind: crate::public_types::S_2aa7ada81c8d15fb8671e98e48efbd3012ac1f259b272d66c043ba41c34f105b, f_diagnostic: crate::wire::WireText)->Self{Self{f_kind, f_diagnostic}}
    pub fn f_kind(&self)->&crate::public_types::S_2aa7ada81c8d15fb8671e98e48efbd3012ac1f259b272d66c043ba41c34f105b{&self.f_kind}
    pub fn f_diagnostic(&self)->&crate::wire::WireText{&self.f_diagnostic}
}

struct B_N_AttemptOutcome_3 {
    identity: std::rc::Rc<()>,
    f_kind: crate::public_types::S_4567f6c6243f53174247b064a157bd5bf4ccc60e84d5adbf718a0b94f1f110f2,
}
#[derive(Clone)] pub struct N_AttemptOutcome_3(std::rc::Rc<std::cell::RefCell<B_N_AttemptOutcome_3>>);
impl N_AttemptOutcome_3 {
    pub fn new(f_kind: crate::public_types::S_4567f6c6243f53174247b064a157bd5bf4ccc60e84d5adbf718a0b94f1f110f2)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_AttemptOutcome_3{identity: std::rc::Rc::new(()), f_kind})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_kind(&self)->crate::public_types::S_4567f6c6243f53174247b064a157bd5bf4ccc60e84d5adbf718a0b94f1f110f2{self.0.borrow().f_kind.clone()}
}
pub struct Z_N_AttemptOutcome_3 {
    f_kind: crate::public_types::S_4567f6c6243f53174247b064a157bd5bf4ccc60e84d5adbf718a0b94f1f110f2,
}
impl Z_N_AttemptOutcome_3 {
    pub fn new(f_kind: crate::public_types::S_4567f6c6243f53174247b064a157bd5bf4ccc60e84d5adbf718a0b94f1f110f2)->Self{Self{f_kind}}
    pub fn f_kind(&self)->&crate::public_types::S_4567f6c6243f53174247b064a157bd5bf4ccc60e84d5adbf718a0b94f1f110f2{&self.f_kind}
}

struct B_N_AttemptOutcome_4 {
    identity: std::rc::Rc<()>,
    f_kind: crate::public_types::S_fa424aa176746c93182ce5e4f75d367a2af1adfcf1edfab7f8bf38a538fa43ad,
    f_code: crate::contracts::port_types_5fc8b8260df2::T_SpeechFailureCode,
    f_diagnostic: crate::wire::WireText,
}
#[derive(Clone)] pub struct N_AttemptOutcome_4(std::rc::Rc<std::cell::RefCell<B_N_AttemptOutcome_4>>);
impl N_AttemptOutcome_4 {
    pub fn new(f_kind: crate::public_types::S_fa424aa176746c93182ce5e4f75d367a2af1adfcf1edfab7f8bf38a538fa43ad, f_code: crate::contracts::port_types_5fc8b8260df2::T_SpeechFailureCode, f_diagnostic: crate::wire::WireText)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_AttemptOutcome_4{identity: std::rc::Rc::new(()), f_kind, f_code, f_diagnostic})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_kind(&self)->crate::public_types::S_fa424aa176746c93182ce5e4f75d367a2af1adfcf1edfab7f8bf38a538fa43ad{self.0.borrow().f_kind.clone()}
    pub fn f_code(&self)->crate::contracts::port_types_5fc8b8260df2::T_SpeechFailureCode{self.0.borrow().f_code.clone()}
    pub fn f_diagnostic(&self)->crate::wire::WireText{self.0.borrow().f_diagnostic.clone()}
}
pub struct Z_N_AttemptOutcome_4 {
    f_kind: crate::public_types::S_fa424aa176746c93182ce5e4f75d367a2af1adfcf1edfab7f8bf38a538fa43ad,
    f_code: crate::contracts::port_types_5fc8b8260df2::T_SpeechFailureCode,
    f_diagnostic: crate::wire::WireText,
}
impl Z_N_AttemptOutcome_4 {
    pub fn new(f_kind: crate::public_types::S_fa424aa176746c93182ce5e4f75d367a2af1adfcf1edfab7f8bf38a538fa43ad, f_code: crate::contracts::port_types_5fc8b8260df2::T_SpeechFailureCode, f_diagnostic: crate::wire::WireText)->Self{Self{f_kind, f_code, f_diagnostic}}
    pub fn f_kind(&self)->&crate::public_types::S_fa424aa176746c93182ce5e4f75d367a2af1adfcf1edfab7f8bf38a538fa43ad{&self.f_kind}
    pub fn f_code(&self)->&crate::contracts::port_types_5fc8b8260df2::T_SpeechFailureCode{&self.f_code}
    pub fn f_diagnostic(&self)->&crate::wire::WireText{&self.f_diagnostic}
}

#[derive(Clone)] pub enum U_AttemptOutcome_0 { V0(crate::public_types::port_request_2fe7cecc32d9::N_AttemptOutcome_1), V1(crate::public_types::port_request_2fe7cecc32d9::N_AttemptOutcome_2), V2(crate::public_types::port_request_2fe7cecc32d9::N_AttemptOutcome_3), V3(crate::public_types::port_request_2fe7cecc32d9::N_AttemptOutcome_4) }

pub enum R_U_AttemptOutcome_0 { V0(super::Snapshot<crate::public_types::port_request_2fe7cecc32d9::Z_N_AttemptOutcome_1>), V1(super::Snapshot<crate::public_types::port_request_2fe7cecc32d9::Z_N_AttemptOutcome_2>), V2(super::Snapshot<crate::public_types::port_request_2fe7cecc32d9::Z_N_AttemptOutcome_3>), V3(super::Snapshot<crate::public_types::port_request_2fe7cecc32d9::Z_N_AttemptOutcome_4>) }

pub type T_AttemptOutcome = crate::public_types::port_request_2fe7cecc32d9::U_AttemptOutcome_0;


#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_RunOptions {
    identity: std::rc::Rc<()>,
    f_sessionId: super::MaybeMissing<crate::wire::WireText>,
    f_timeZone: super::MaybeMissing<crate::wire::WireText>,
    f_onNotification: super::MaybeMissing<super::NativeCallable<super::Unknown, (crate::public_types::port_types_ffd36aa1e0a0::T_HarnessNotification,), Vec<super::Unknown>, super::IgnoredReturn>>,
}
#[derive(Clone)] pub struct T_RunOptions(std::rc::Rc<std::cell::RefCell<D_RunOptions>>);
impl T_RunOptions {
    pub fn new(f_sessionId: super::MaybeMissing<crate::wire::WireText>, f_timeZone: super::MaybeMissing<crate::wire::WireText>, f_onNotification: super::MaybeMissing<super::NativeCallable<super::Unknown, (crate::public_types::port_types_ffd36aa1e0a0::T_HarnessNotification,), Vec<super::Unknown>, super::IgnoredReturn>>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_RunOptions{identity: std::rc::Rc::new(()), f_sessionId, f_timeZone, f_onNotification})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_sessionId(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_sessionId.clone()}
    pub fn set_f_sessionId(&self,value:super::MaybeMissing<crate::wire::WireText>){self.0.borrow_mut().f_sessionId=value;}
    pub fn f_timeZone(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_timeZone.clone()}
    pub fn set_f_timeZone(&self,value:super::MaybeMissing<crate::wire::WireText>){self.0.borrow_mut().f_timeZone=value;}
    pub fn f_onNotification(&self)->super::MaybeMissing<super::NativeCallable<super::Unknown, (crate::public_types::port_types_ffd36aa1e0a0::T_HarnessNotification,), Vec<super::Unknown>, super::IgnoredReturn>>{self.0.borrow().f_onNotification.clone()}
    pub fn set_f_onNotification(&self,value:super::MaybeMissing<super::NativeCallable<super::Unknown, (crate::public_types::port_types_ffd36aa1e0a0::T_HarnessNotification,), Vec<super::Unknown>, super::IgnoredReturn>>){self.0.borrow_mut().f_onNotification=value;}
}


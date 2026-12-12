#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct B_N_RuntimeConsoleBackendEvent_1<P_0: super::StringValue> {
    identity: std::rc::Rc<()>,
    f_type: crate::public_types::S_0e69218921788e976304db5d8ee0dc40c36aa108e513d17b4f765ade0f221b80,
    f_event: crate::public_types::port_console_93342c619b8c::T_RuntimeConsoleEvent<P_0>,
}
#[derive(Clone)] pub struct N_RuntimeConsoleBackendEvent_1<P_0: super::StringValue>(std::rc::Rc<std::cell::RefCell<B_N_RuntimeConsoleBackendEvent_1<P_0>>>);
impl<P_0: super::StringValue> N_RuntimeConsoleBackendEvent_1<P_0> {
    pub fn new(f_type: crate::public_types::S_0e69218921788e976304db5d8ee0dc40c36aa108e513d17b4f765ade0f221b80, f_event: crate::public_types::port_console_93342c619b8c::T_RuntimeConsoleEvent<P_0>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_RuntimeConsoleBackendEvent_1{identity: std::rc::Rc::new(()), f_type, f_event})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_type(&self)->crate::public_types::S_0e69218921788e976304db5d8ee0dc40c36aa108e513d17b4f765ade0f221b80{self.0.borrow().f_type.clone()}
    pub fn f_event(&self)->crate::public_types::port_console_93342c619b8c::T_RuntimeConsoleEvent<P_0>{self.0.borrow().f_event.clone()}
}

struct B_N_RuntimeConsoleBackendEvent_2<P_0: super::StringValue> {
    identity: std::rc::Rc<()>,
    f_type: crate::public_types::S_8e5e3ec026e65e386f7c13cdca57bf8f7802cc5371a60167e7dd4f726ebe99c8,
    f_event: crate::public_types::port_console_93342c619b8c::T_RuntimeExceptionEvent<P_0>,
}
#[derive(Clone)] pub struct N_RuntimeConsoleBackendEvent_2<P_0: super::StringValue>(std::rc::Rc<std::cell::RefCell<B_N_RuntimeConsoleBackendEvent_2<P_0>>>);
impl<P_0: super::StringValue> N_RuntimeConsoleBackendEvent_2<P_0> {
    pub fn new(f_type: crate::public_types::S_8e5e3ec026e65e386f7c13cdca57bf8f7802cc5371a60167e7dd4f726ebe99c8, f_event: crate::public_types::port_console_93342c619b8c::T_RuntimeExceptionEvent<P_0>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_RuntimeConsoleBackendEvent_2{identity: std::rc::Rc::new(()), f_type, f_event})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_type(&self)->crate::public_types::S_8e5e3ec026e65e386f7c13cdca57bf8f7802cc5371a60167e7dd4f726ebe99c8{self.0.borrow().f_type.clone()}
    pub fn f_event(&self)->crate::public_types::port_console_93342c619b8c::T_RuntimeExceptionEvent<P_0>{self.0.borrow().f_event.clone()}
}

#[derive(Clone)] pub enum U_RuntimeConsoleBackendEvent_0<P_0: super::StringValue> { V0(crate::public_types::port_console_93342c619b8c::N_RuntimeConsoleBackendEvent_1<P_0>), V1(crate::public_types::port_console_93342c619b8c::N_RuntimeConsoleBackendEvent_2<P_0>) }

pub struct A_RuntimeConsoleBackendEvent<P_0: super::StringValue>(std::marker::PhantomData<fn()->(P_0,)>);
pub trait Y_RuntimeConsoleBackendEvent { type Output; }
impl<P_0: super::StringValue> Y_RuntimeConsoleBackendEvent for A_RuntimeConsoleBackendEvent<P_0> {type Output=crate::public_types::port_console_93342c619b8c::U_RuntimeConsoleBackendEvent_0<P_0>;}
pub type T_RuntimeConsoleBackendEvent<P_0> = <A_RuntimeConsoleBackendEvent<P_0> as Y_RuntimeConsoleBackendEvent>::Output;

struct D_RuntimeConsoleEvent<P_0: super::StringValue> {
    identity: std::rc::Rc<()>,
    f_type: crate::contracts::port_console_93342c619b8c::T_RuntimeConsoleType,
    f_arguments: super::ReadonlyArray<crate::public_types::port_remote_object_5310cce89f91::T_RuntimeRemoteObject<P_0>>,
    f_timestamp: f64,
    f_contextId: super::MaybeMissing<f64>,
    f_stackTrace: super::MaybeMissing<crate::public_types::port_errors_4e5a8234812e::T_RuntimeStackTrace>,
}
#[derive(Clone)] pub struct T_RuntimeConsoleEvent<P_0: super::StringValue>(std::rc::Rc<std::cell::RefCell<D_RuntimeConsoleEvent<P_0>>>);
impl<P_0: super::StringValue> T_RuntimeConsoleEvent<P_0> {
    pub fn new(f_type: crate::contracts::port_console_93342c619b8c::T_RuntimeConsoleType, f_arguments: super::ReadonlyArray<crate::public_types::port_remote_object_5310cce89f91::T_RuntimeRemoteObject<P_0>>, f_timestamp: f64, f_contextId: super::MaybeMissing<f64>, f_stackTrace: super::MaybeMissing<crate::public_types::port_errors_4e5a8234812e::T_RuntimeStackTrace>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_RuntimeConsoleEvent{identity: std::rc::Rc::new(()), f_type, f_arguments, f_timestamp, f_contextId, f_stackTrace})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_type(&self)->crate::contracts::port_console_93342c619b8c::T_RuntimeConsoleType{self.0.borrow().f_type.clone()}
    pub fn f_arguments(&self)->super::ReadonlyArray<crate::public_types::port_remote_object_5310cce89f91::T_RuntimeRemoteObject<P_0>>{self.0.borrow().f_arguments.clone()}
    pub fn f_timestamp(&self)->f64{self.0.borrow().f_timestamp.clone()}
    pub fn f_contextId(&self)->super::MaybeMissing<f64>{self.0.borrow().f_contextId.clone()}
    pub fn f_stackTrace(&self)->super::MaybeMissing<crate::public_types::port_errors_4e5a8234812e::T_RuntimeStackTrace>{self.0.borrow().f_stackTrace.clone()}
}

struct D_RuntimeExceptionEvent<P_0: super::StringValue> {
    identity: std::rc::Rc<()>,
    f_timestamp: f64,
    f_contextId: super::MaybeMissing<f64>,
    f_details: crate::public_types::port_errors_4e5a8234812e::T_RuntimeExceptionDetails<P_0>,
}
#[derive(Clone)] pub struct T_RuntimeExceptionEvent<P_0: super::StringValue>(std::rc::Rc<std::cell::RefCell<D_RuntimeExceptionEvent<P_0>>>);
impl<P_0: super::StringValue> T_RuntimeExceptionEvent<P_0> {
    pub fn new(f_timestamp: f64, f_contextId: super::MaybeMissing<f64>, f_details: crate::public_types::port_errors_4e5a8234812e::T_RuntimeExceptionDetails<P_0>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_RuntimeExceptionEvent{identity: std::rc::Rc::new(()), f_timestamp, f_contextId, f_details})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_timestamp(&self)->f64{self.0.borrow().f_timestamp.clone()}
    pub fn f_contextId(&self)->super::MaybeMissing<f64>{self.0.borrow().f_contextId.clone()}
    pub fn f_details(&self)->crate::public_types::port_errors_4e5a8234812e::T_RuntimeExceptionDetails<P_0>{self.0.borrow().f_details.clone()}
}

pub type G_bc2818e0fec0c2c0d4abf26906fcd3ea77938b47370583585d98f33d34319d54 = crate::public_types::port_console_93342c619b8c::T_RuntimeConsoleBackendEvent<crate::public_types::port_ids_ad921bc4de48::T_ClientRemoteObjectHandle>;

pub use crate::contracts::port_console_93342c619b8c::T_RuntimeConsoleType as T_RuntimeConsoleType;


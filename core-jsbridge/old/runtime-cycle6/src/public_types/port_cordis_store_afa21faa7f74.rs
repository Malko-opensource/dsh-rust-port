#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct B_N_CordisTreeStoreEvent_1 {
    identity: std::rc::Rc<()>,
    f_type: crate::public_types::S_611b27c3e6b3c960212af9f0f676aae65146512ccb9ceab636a95b7eec892659,
    f_source: crate::public_types::port_observation_a03fa3b7de88::T_InspectorSourceDescriptor,
}
#[derive(Clone)] pub struct N_CordisTreeStoreEvent_1(std::rc::Rc<std::cell::RefCell<B_N_CordisTreeStoreEvent_1>>);
impl N_CordisTreeStoreEvent_1 {
    pub fn new(f_type: crate::public_types::S_611b27c3e6b3c960212af9f0f676aae65146512ccb9ceab636a95b7eec892659, f_source: crate::public_types::port_observation_a03fa3b7de88::T_InspectorSourceDescriptor)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_CordisTreeStoreEvent_1{identity: std::rc::Rc::new(()), f_type, f_source})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_type(&self)->crate::public_types::S_611b27c3e6b3c960212af9f0f676aae65146512ccb9ceab636a95b7eec892659{self.0.borrow().f_type.clone()}
    pub fn f_source(&self)->crate::public_types::port_observation_a03fa3b7de88::T_InspectorSourceDescriptor{self.0.borrow().f_source.clone()}
}
pub struct Z_N_CordisTreeStoreEvent_1 {
    f_type: crate::public_types::S_611b27c3e6b3c960212af9f0f676aae65146512ccb9ceab636a95b7eec892659,
    f_source: super::Snapshot<crate::public_types::port_observation_a03fa3b7de88::F_InspectorSourceDescriptor>,
}
impl Z_N_CordisTreeStoreEvent_1 {
    pub fn new(f_type: crate::public_types::S_611b27c3e6b3c960212af9f0f676aae65146512ccb9ceab636a95b7eec892659, f_source: super::Snapshot<crate::public_types::port_observation_a03fa3b7de88::F_InspectorSourceDescriptor>)->Self{Self{f_type, f_source}}
    pub fn f_type(&self)->&crate::public_types::S_611b27c3e6b3c960212af9f0f676aae65146512ccb9ceab636a95b7eec892659{&self.f_type}
    pub fn f_source(&self)->&super::Snapshot<crate::public_types::port_observation_a03fa3b7de88::F_InspectorSourceDescriptor>{&self.f_source}
}

struct B_N_CordisTreeStoreEvent_2 {
    identity: std::rc::Rc<()>,
    f_type: crate::public_types::S_9a16460a76b2e2464593c6ea7b6796274d83be5affb16fd60500eeab9c12ffaa,
    f_source: crate::public_types::port_observation_a03fa3b7de88::T_InspectorSourceDescriptor,
}
#[derive(Clone)] pub struct N_CordisTreeStoreEvent_2(std::rc::Rc<std::cell::RefCell<B_N_CordisTreeStoreEvent_2>>);
impl N_CordisTreeStoreEvent_2 {
    pub fn new(f_type: crate::public_types::S_9a16460a76b2e2464593c6ea7b6796274d83be5affb16fd60500eeab9c12ffaa, f_source: crate::public_types::port_observation_a03fa3b7de88::T_InspectorSourceDescriptor)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_CordisTreeStoreEvent_2{identity: std::rc::Rc::new(()), f_type, f_source})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_type(&self)->crate::public_types::S_9a16460a76b2e2464593c6ea7b6796274d83be5affb16fd60500eeab9c12ffaa{self.0.borrow().f_type.clone()}
    pub fn f_source(&self)->crate::public_types::port_observation_a03fa3b7de88::T_InspectorSourceDescriptor{self.0.borrow().f_source.clone()}
}
pub struct Z_N_CordisTreeStoreEvent_2 {
    f_type: crate::public_types::S_9a16460a76b2e2464593c6ea7b6796274d83be5affb16fd60500eeab9c12ffaa,
    f_source: super::Snapshot<crate::public_types::port_observation_a03fa3b7de88::F_InspectorSourceDescriptor>,
}
impl Z_N_CordisTreeStoreEvent_2 {
    pub fn new(f_type: crate::public_types::S_9a16460a76b2e2464593c6ea7b6796274d83be5affb16fd60500eeab9c12ffaa, f_source: super::Snapshot<crate::public_types::port_observation_a03fa3b7de88::F_InspectorSourceDescriptor>)->Self{Self{f_type, f_source}}
    pub fn f_type(&self)->&crate::public_types::S_9a16460a76b2e2464593c6ea7b6796274d83be5affb16fd60500eeab9c12ffaa{&self.f_type}
    pub fn f_source(&self)->&super::Snapshot<crate::public_types::port_observation_a03fa3b7de88::F_InspectorSourceDescriptor>{&self.f_source}
}

#[derive(Clone)] pub enum U_CordisTreeStoreEvent_0 { V0(crate::public_types::port_cordis_store_afa21faa7f74::N_CordisTreeStoreEvent_1), V1(crate::public_types::port_cordis_store_afa21faa7f74::N_CordisTreeStoreEvent_2) }

pub enum R_U_CordisTreeStoreEvent_0 { V0(super::Snapshot<crate::public_types::port_cordis_store_afa21faa7f74::Z_N_CordisTreeStoreEvent_1>), V1(super::Snapshot<crate::public_types::port_cordis_store_afa21faa7f74::Z_N_CordisTreeStoreEvent_2>) }

pub type T_CordisTreeStoreEvent = crate::public_types::port_cordis_store_afa21faa7f74::U_CordisTreeStoreEvent_0;


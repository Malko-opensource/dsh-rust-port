#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct B_N_DesktopPublishResult_1 {
    identity: std::rc::Rc<()>,
    f_status: crate::public_types::S_8ace718207dd793346ef234f111009a7c60689ac5c9d016af36586b581ca42fd,
}
#[derive(Clone)] pub struct N_DesktopPublishResult_1(std::rc::Rc<std::cell::RefCell<B_N_DesktopPublishResult_1>>);
impl N_DesktopPublishResult_1 {
    pub fn new(f_status: crate::public_types::S_8ace718207dd793346ef234f111009a7c60689ac5c9d016af36586b581ca42fd)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_DesktopPublishResult_1{identity: std::rc::Rc::new(()), f_status})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_status(&self)->crate::public_types::S_8ace718207dd793346ef234f111009a7c60689ac5c9d016af36586b581ca42fd{self.0.borrow().f_status.clone()}
}
pub struct Z_N_DesktopPublishResult_1 {
    f_status: crate::public_types::S_8ace718207dd793346ef234f111009a7c60689ac5c9d016af36586b581ca42fd,
}
impl Z_N_DesktopPublishResult_1 {
    pub fn new(f_status: crate::public_types::S_8ace718207dd793346ef234f111009a7c60689ac5c9d016af36586b581ca42fd)->Self{Self{f_status}}
    pub fn f_status(&self)->&crate::public_types::S_8ace718207dd793346ef234f111009a7c60689ac5c9d016af36586b581ca42fd{&self.f_status}
}

struct B_N_DesktopPublishResult_2 {
    identity: std::rc::Rc<()>,
    f_status: crate::public_types::S_240b6fb3ffd8981de9dd8a9a78717e2dc468a0e86efdf16cca4693529947f3a7,
    f_cause: super::Unknown,
}
#[derive(Clone)] pub struct N_DesktopPublishResult_2(std::rc::Rc<std::cell::RefCell<B_N_DesktopPublishResult_2>>);
impl N_DesktopPublishResult_2 {
    pub fn new(f_status: crate::public_types::S_240b6fb3ffd8981de9dd8a9a78717e2dc468a0e86efdf16cca4693529947f3a7, f_cause: super::Unknown)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_DesktopPublishResult_2{identity: std::rc::Rc::new(()), f_status, f_cause})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_status(&self)->crate::public_types::S_240b6fb3ffd8981de9dd8a9a78717e2dc468a0e86efdf16cca4693529947f3a7{self.0.borrow().f_status.clone()}
    pub fn f_cause(&self)->super::Unknown{self.0.borrow().f_cause.clone()}
}

#[derive(Clone)] pub enum U_DesktopPublishResult_0 { V0(crate::public_types::port_desktop_publish_5feed7cd2708::N_DesktopPublishResult_1), V1(crate::public_types::port_desktop_publish_5feed7cd2708::N_DesktopPublishResult_2) }

pub type T_DesktopPublishResult = crate::public_types::port_desktop_publish_5feed7cd2708::U_DesktopPublishResult_0;


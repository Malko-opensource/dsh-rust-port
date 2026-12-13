#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_TunnelStreamUplinkItemFrame {
    identity: std::rc::Rc<()>,
    f_t: crate::public_types::S_5b0bd6087382bb5815b1831b9e2541e247f6f79d26fd7c3f2710730fd64322d6,
    f_id: crate::public_types::port_frames_36d5da625e5c::T_TunnelRequestId,
    f_value: super::MaybeMissing<super::Unknown>,
}
#[derive(Clone)] pub struct T_TunnelStreamUplinkItemFrame(std::rc::Rc<std::cell::RefCell<D_TunnelStreamUplinkItemFrame>>);
impl T_TunnelStreamUplinkItemFrame {
    pub fn new(f_t: crate::public_types::S_5b0bd6087382bb5815b1831b9e2541e247f6f79d26fd7c3f2710730fd64322d6, f_id: crate::public_types::port_frames_36d5da625e5c::T_TunnelRequestId, f_value: super::MaybeMissing<super::Unknown>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_TunnelStreamUplinkItemFrame{identity: std::rc::Rc::new(()), f_t, f_id, f_value})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_t(&self)->crate::public_types::S_5b0bd6087382bb5815b1831b9e2541e247f6f79d26fd7c3f2710730fd64322d6{self.0.borrow().f_t.clone()}
    pub fn f_id(&self)->crate::public_types::port_frames_36d5da625e5c::T_TunnelRequestId{self.0.borrow().f_id.clone()}
    pub fn f_value(&self)->super::MaybeMissing<super::Unknown>{self.0.borrow().f_value.clone()}
}

#[derive(Clone)] pub enum U_TunnelRequestId_0 { V0(crate::wire::WireText), V1(f64) }

pub enum R_U_TunnelRequestId_0 { V0(crate::wire::WireText), V1(f64) }

pub type T_TunnelRequestId = crate::public_types::port_frames_36d5da625e5c::U_TunnelRequestId_0;

struct D_TunnelStreamItemFrame {
    identity: std::rc::Rc<()>,
    f_t: crate::public_types::S_d608c76527c1109e766dad7ca7bf1a1ae8543a0bfb4a0bef1448f8d9c393ea35,
    f_id: crate::public_types::port_frames_36d5da625e5c::T_TunnelRequestId,
    f_value: super::MaybeMissing<super::Unknown>,
}
#[derive(Clone)] pub struct T_TunnelStreamItemFrame(std::rc::Rc<std::cell::RefCell<D_TunnelStreamItemFrame>>);
impl T_TunnelStreamItemFrame {
    pub fn new(f_t: crate::public_types::S_d608c76527c1109e766dad7ca7bf1a1ae8543a0bfb4a0bef1448f8d9c393ea35, f_id: crate::public_types::port_frames_36d5da625e5c::T_TunnelRequestId, f_value: super::MaybeMissing<super::Unknown>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_TunnelStreamItemFrame{identity: std::rc::Rc::new(()), f_t, f_id, f_value})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_t(&self)->crate::public_types::S_d608c76527c1109e766dad7ca7bf1a1ae8543a0bfb4a0bef1448f8d9c393ea35{self.0.borrow().f_t.clone()}
    pub fn f_id(&self)->crate::public_types::port_frames_36d5da625e5c::T_TunnelRequestId{self.0.borrow().f_id.clone()}
    pub fn f_value(&self)->super::MaybeMissing<super::Unknown>{self.0.borrow().f_value.clone()}
}

struct D_TunnelStreamOpenFrame {
    identity: std::rc::Rc<()>,
    f_t: crate::public_types::S_f548713923151a701eb38f193f66aa64b12651ce06bf09555f9cbde2d0e8815e,
    f_id: crate::public_types::port_frames_36d5da625e5c::T_TunnelRequestId,
    f_endpoint: crate::wire::WireText,
    f_payload: super::Unknown,
}
#[derive(Clone)] pub struct T_TunnelStreamOpenFrame(std::rc::Rc<std::cell::RefCell<D_TunnelStreamOpenFrame>>);
impl T_TunnelStreamOpenFrame {
    pub fn new(f_t: crate::public_types::S_f548713923151a701eb38f193f66aa64b12651ce06bf09555f9cbde2d0e8815e, f_id: crate::public_types::port_frames_36d5da625e5c::T_TunnelRequestId, f_endpoint: crate::wire::WireText, f_payload: super::Unknown)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_TunnelStreamOpenFrame{identity: std::rc::Rc::new(()), f_t, f_id, f_endpoint, f_payload})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_t(&self)->crate::public_types::S_f548713923151a701eb38f193f66aa64b12651ce06bf09555f9cbde2d0e8815e{self.0.borrow().f_t.clone()}
    pub fn f_id(&self)->crate::public_types::port_frames_36d5da625e5c::T_TunnelRequestId{self.0.borrow().f_id.clone()}
    pub fn f_endpoint(&self)->crate::wire::WireText{self.0.borrow().f_endpoint.clone()}
    pub fn f_payload(&self)->super::Unknown{self.0.borrow().f_payload.clone()}
}


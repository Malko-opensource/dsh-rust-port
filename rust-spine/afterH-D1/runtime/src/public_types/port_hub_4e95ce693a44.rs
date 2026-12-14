#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct B_N_InspectorSourceEvent_1 {
    identity: std::rc::Rc<()>,
    f_type: crate::public_types::S_919e95258963e45bdd768399c0f935a4b83084d42ffe6fc009770e028991397f,
    f_source: crate::public_types::port_observation_a03fa3b7de88::T_InspectorSourceDescriptor,
}
#[derive(Clone)] pub struct N_InspectorSourceEvent_1(std::rc::Rc<std::cell::RefCell<B_N_InspectorSourceEvent_1>>);
impl N_InspectorSourceEvent_1 {
    pub fn new(f_type: crate::public_types::S_919e95258963e45bdd768399c0f935a4b83084d42ffe6fc009770e028991397f, f_source: crate::public_types::port_observation_a03fa3b7de88::T_InspectorSourceDescriptor)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_InspectorSourceEvent_1{identity: std::rc::Rc::new(()), f_type, f_source})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_type(&self)->crate::public_types::S_919e95258963e45bdd768399c0f935a4b83084d42ffe6fc009770e028991397f{self.0.borrow().f_type.clone()}
    pub fn f_source(&self)->crate::public_types::port_observation_a03fa3b7de88::T_InspectorSourceDescriptor{self.0.borrow().f_source.clone()}
}
pub struct Z_N_InspectorSourceEvent_1 {
    f_type: crate::public_types::S_919e95258963e45bdd768399c0f935a4b83084d42ffe6fc009770e028991397f,
    f_source: super::Snapshot<crate::public_types::port_observation_a03fa3b7de88::F_InspectorSourceDescriptor>,
}
impl Z_N_InspectorSourceEvent_1 {
    pub fn new(f_type: crate::public_types::S_919e95258963e45bdd768399c0f935a4b83084d42ffe6fc009770e028991397f, f_source: super::Snapshot<crate::public_types::port_observation_a03fa3b7de88::F_InspectorSourceDescriptor>)->Self{Self{f_type, f_source}}
    pub fn f_type(&self)->&crate::public_types::S_919e95258963e45bdd768399c0f935a4b83084d42ffe6fc009770e028991397f{&self.f_type}
    pub fn f_source(&self)->&super::Snapshot<crate::public_types::port_observation_a03fa3b7de88::F_InspectorSourceDescriptor>{&self.f_source}
}

struct B_N_InspectorSourceEvent_2 {
    identity: std::rc::Rc<()>,
    f_type: crate::public_types::S_b576622fe8bfb3890fb538fe1eb9ac6050c3f6ed2407d239873f80d6acbe073d,
    f_source: crate::public_types::port_observation_a03fa3b7de88::T_InspectorSourceDescriptor,
    f_reason: crate::wire::WireText,
}
#[derive(Clone)] pub struct N_InspectorSourceEvent_2(std::rc::Rc<std::cell::RefCell<B_N_InspectorSourceEvent_2>>);
impl N_InspectorSourceEvent_2 {
    pub fn new(f_type: crate::public_types::S_b576622fe8bfb3890fb538fe1eb9ac6050c3f6ed2407d239873f80d6acbe073d, f_source: crate::public_types::port_observation_a03fa3b7de88::T_InspectorSourceDescriptor, f_reason: crate::wire::WireText)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_InspectorSourceEvent_2{identity: std::rc::Rc::new(()), f_type, f_source, f_reason})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_type(&self)->crate::public_types::S_b576622fe8bfb3890fb538fe1eb9ac6050c3f6ed2407d239873f80d6acbe073d{self.0.borrow().f_type.clone()}
    pub fn f_source(&self)->crate::public_types::port_observation_a03fa3b7de88::T_InspectorSourceDescriptor{self.0.borrow().f_source.clone()}
    pub fn f_reason(&self)->crate::wire::WireText{self.0.borrow().f_reason.clone()}
}
pub struct Z_N_InspectorSourceEvent_2 {
    f_type: crate::public_types::S_b576622fe8bfb3890fb538fe1eb9ac6050c3f6ed2407d239873f80d6acbe073d,
    f_source: super::Snapshot<crate::public_types::port_observation_a03fa3b7de88::F_InspectorSourceDescriptor>,
    f_reason: crate::wire::WireText,
}
impl Z_N_InspectorSourceEvent_2 {
    pub fn new(f_type: crate::public_types::S_b576622fe8bfb3890fb538fe1eb9ac6050c3f6ed2407d239873f80d6acbe073d, f_source: super::Snapshot<crate::public_types::port_observation_a03fa3b7de88::F_InspectorSourceDescriptor>, f_reason: crate::wire::WireText)->Self{Self{f_type, f_source, f_reason}}
    pub fn f_type(&self)->&crate::public_types::S_b576622fe8bfb3890fb538fe1eb9ac6050c3f6ed2407d239873f80d6acbe073d{&self.f_type}
    pub fn f_source(&self)->&super::Snapshot<crate::public_types::port_observation_a03fa3b7de88::F_InspectorSourceDescriptor>{&self.f_source}
    pub fn f_reason(&self)->&crate::wire::WireText{&self.f_reason}
}

struct B_N_InspectorSourceEvent_3 {
    identity: std::rc::Rc<()>,
    f_type: crate::public_types::S_d315a6b6e286a6662fb85ddbf3ca21aa9bd84435f2d4e2ff8019ec7038577b30,
    f_source: crate::public_types::port_observation_a03fa3b7de88::T_InspectorSourceDescriptor,
    f_frame: crate::public_types::port_frames_564a31419d79::T_ClientRuntimeResponseFrame,
}
#[derive(Clone)] pub struct N_InspectorSourceEvent_3(std::rc::Rc<std::cell::RefCell<B_N_InspectorSourceEvent_3>>);
impl N_InspectorSourceEvent_3 {
    pub fn new(f_type: crate::public_types::S_d315a6b6e286a6662fb85ddbf3ca21aa9bd84435f2d4e2ff8019ec7038577b30, f_source: crate::public_types::port_observation_a03fa3b7de88::T_InspectorSourceDescriptor, f_frame: crate::public_types::port_frames_564a31419d79::T_ClientRuntimeResponseFrame)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_InspectorSourceEvent_3{identity: std::rc::Rc::new(()), f_type, f_source, f_frame})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_type(&self)->crate::public_types::S_d315a6b6e286a6662fb85ddbf3ca21aa9bd84435f2d4e2ff8019ec7038577b30{self.0.borrow().f_type.clone()}
    pub fn f_source(&self)->crate::public_types::port_observation_a03fa3b7de88::T_InspectorSourceDescriptor{self.0.borrow().f_source.clone()}
    pub fn f_frame(&self)->crate::public_types::port_frames_564a31419d79::T_ClientRuntimeResponseFrame{self.0.borrow().f_frame.clone()}
}

struct B_N_InspectorSourceEvent_4 {
    identity: std::rc::Rc<()>,
    f_type: crate::public_types::S_742dd0876c86e519802260ac9420ca28b2a39a7570738e57cec286a21fdd6427,
    f_source: crate::public_types::port_observation_a03fa3b7de88::T_InspectorSourceDescriptor,
    f_frame: crate::public_types::port_console_frames_666382710a96::T_ClientConsoleEventFrame,
}
#[derive(Clone)] pub struct N_InspectorSourceEvent_4(std::rc::Rc<std::cell::RefCell<B_N_InspectorSourceEvent_4>>);
impl N_InspectorSourceEvent_4 {
    pub fn new(f_type: crate::public_types::S_742dd0876c86e519802260ac9420ca28b2a39a7570738e57cec286a21fdd6427, f_source: crate::public_types::port_observation_a03fa3b7de88::T_InspectorSourceDescriptor, f_frame: crate::public_types::port_console_frames_666382710a96::T_ClientConsoleEventFrame)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_InspectorSourceEvent_4{identity: std::rc::Rc::new(()), f_type, f_source, f_frame})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_type(&self)->crate::public_types::S_742dd0876c86e519802260ac9420ca28b2a39a7570738e57cec286a21fdd6427{self.0.borrow().f_type.clone()}
    pub fn f_source(&self)->crate::public_types::port_observation_a03fa3b7de88::T_InspectorSourceDescriptor{self.0.borrow().f_source.clone()}
    pub fn f_frame(&self)->crate::public_types::port_console_frames_666382710a96::T_ClientConsoleEventFrame{self.0.borrow().f_frame.clone()}
}

struct B_N_InspectorSourceEvent_5 {
    identity: std::rc::Rc<()>,
    f_type: crate::public_types::S_5cf1e8d0a3c84960089fc3d3cd6fe30e30c84b9d5168c1f2903f41eb0c704af5,
    f_source: crate::public_types::port_observation_a03fa3b7de88::T_InspectorSourceDescriptor,
    f_frame: crate::public_types::port_frames_9f895eeb7b91::T_ClientSourceResponseFrame,
}
#[derive(Clone)] pub struct N_InspectorSourceEvent_5(std::rc::Rc<std::cell::RefCell<B_N_InspectorSourceEvent_5>>);
impl N_InspectorSourceEvent_5 {
    pub fn new(f_type: crate::public_types::S_5cf1e8d0a3c84960089fc3d3cd6fe30e30c84b9d5168c1f2903f41eb0c704af5, f_source: crate::public_types::port_observation_a03fa3b7de88::T_InspectorSourceDescriptor, f_frame: crate::public_types::port_frames_9f895eeb7b91::T_ClientSourceResponseFrame)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_InspectorSourceEvent_5{identity: std::rc::Rc::new(()), f_type, f_source, f_frame})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_type(&self)->crate::public_types::S_5cf1e8d0a3c84960089fc3d3cd6fe30e30c84b9d5168c1f2903f41eb0c704af5{self.0.borrow().f_type.clone()}
    pub fn f_source(&self)->crate::public_types::port_observation_a03fa3b7de88::T_InspectorSourceDescriptor{self.0.borrow().f_source.clone()}
    pub fn f_frame(&self)->crate::public_types::port_frames_9f895eeb7b91::T_ClientSourceResponseFrame{self.0.borrow().f_frame.clone()}
}
pub struct Z_N_InspectorSourceEvent_5 {
    f_type: crate::public_types::S_5cf1e8d0a3c84960089fc3d3cd6fe30e30c84b9d5168c1f2903f41eb0c704af5,
    f_source: super::Snapshot<crate::public_types::port_observation_a03fa3b7de88::F_InspectorSourceDescriptor>,
    f_frame: super::Snapshot<crate::public_types::port_frames_9f895eeb7b91::F_ClientSourceResponseFrame>,
}
impl Z_N_InspectorSourceEvent_5 {
    pub fn new(f_type: crate::public_types::S_5cf1e8d0a3c84960089fc3d3cd6fe30e30c84b9d5168c1f2903f41eb0c704af5, f_source: super::Snapshot<crate::public_types::port_observation_a03fa3b7de88::F_InspectorSourceDescriptor>, f_frame: super::Snapshot<crate::public_types::port_frames_9f895eeb7b91::F_ClientSourceResponseFrame>)->Self{Self{f_type, f_source, f_frame}}
    pub fn f_type(&self)->&crate::public_types::S_5cf1e8d0a3c84960089fc3d3cd6fe30e30c84b9d5168c1f2903f41eb0c704af5{&self.f_type}
    pub fn f_source(&self)->&super::Snapshot<crate::public_types::port_observation_a03fa3b7de88::F_InspectorSourceDescriptor>{&self.f_source}
    pub fn f_frame(&self)->&super::Snapshot<crate::public_types::port_frames_9f895eeb7b91::F_ClientSourceResponseFrame>{&self.f_frame}
}

#[derive(Clone)] pub enum U_InspectorSourceEvent_0 { V0(crate::public_types::port_hub_4e95ce693a44::N_InspectorSourceEvent_1), V1(crate::public_types::port_hub_4e95ce693a44::N_InspectorSourceEvent_2), V2(crate::public_types::port_hub_4e95ce693a44::N_InspectorSourceEvent_3), V3(crate::public_types::port_hub_4e95ce693a44::N_InspectorSourceEvent_4), V4(crate::public_types::port_hub_4e95ce693a44::N_InspectorSourceEvent_5) }

pub type T_InspectorSourceEvent = crate::public_types::port_hub_4e95ce693a44::U_InspectorSourceEvent_0;


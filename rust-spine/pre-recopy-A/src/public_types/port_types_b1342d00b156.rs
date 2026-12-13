#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct B_N_SharedTextureHostRequest_1 {
    identity: std::rc::Rc<()>,
    f_op: crate::public_types::S_ed57be7411e445b330ac66d8c5d4e472a175fc9200ebc8d4a559e643aedce7d7,
}
#[derive(Clone)] pub struct N_SharedTextureHostRequest_1(std::rc::Rc<std::cell::RefCell<B_N_SharedTextureHostRequest_1>>);
impl N_SharedTextureHostRequest_1 {
    pub fn new(f_op: crate::public_types::S_ed57be7411e445b330ac66d8c5d4e472a175fc9200ebc8d4a559e643aedce7d7)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_SharedTextureHostRequest_1{identity: std::rc::Rc::new(()), f_op})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_op(&self)->crate::public_types::S_ed57be7411e445b330ac66d8c5d4e472a175fc9200ebc8d4a559e643aedce7d7{self.0.borrow().f_op.clone()}
    pub fn set_f_op(&self,value:crate::public_types::S_ed57be7411e445b330ac66d8c5d4e472a175fc9200ebc8d4a559e643aedce7d7){self.0.borrow_mut().f_op=value;}
}
pub struct Z_N_SharedTextureHostRequest_1 {
    f_op: crate::public_types::S_ed57be7411e445b330ac66d8c5d4e472a175fc9200ebc8d4a559e643aedce7d7,
}
impl Z_N_SharedTextureHostRequest_1 {
    pub fn new(f_op: crate::public_types::S_ed57be7411e445b330ac66d8c5d4e472a175fc9200ebc8d4a559e643aedce7d7)->Self{Self{f_op}}
    pub fn f_op(&self)->&crate::public_types::S_ed57be7411e445b330ac66d8c5d4e472a175fc9200ebc8d4a559e643aedce7d7{&self.f_op}
}

struct B_N_SharedTextureHostRequest_2 {
    identity: std::rc::Rc<()>,
    f_op: crate::public_types::S_cbadf5f0e598a144ec96a711db741c6f756228e41c19ea080e44e5e730e80163,
    f_timeoutMs: f64,
}
#[derive(Clone)] pub struct N_SharedTextureHostRequest_2(std::rc::Rc<std::cell::RefCell<B_N_SharedTextureHostRequest_2>>);
impl N_SharedTextureHostRequest_2 {
    pub fn new(f_op: crate::public_types::S_cbadf5f0e598a144ec96a711db741c6f756228e41c19ea080e44e5e730e80163, f_timeoutMs: f64)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_SharedTextureHostRequest_2{identity: std::rc::Rc::new(()), f_op, f_timeoutMs})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_op(&self)->crate::public_types::S_cbadf5f0e598a144ec96a711db741c6f756228e41c19ea080e44e5e730e80163{self.0.borrow().f_op.clone()}
    pub fn set_f_op(&self,value:crate::public_types::S_cbadf5f0e598a144ec96a711db741c6f756228e41c19ea080e44e5e730e80163){self.0.borrow_mut().f_op=value;}
    pub fn f_timeoutMs(&self)->f64{self.0.borrow().f_timeoutMs.clone()}
    pub fn set_f_timeoutMs(&self,value:f64){self.0.borrow_mut().f_timeoutMs=value;}
}
pub struct Z_N_SharedTextureHostRequest_2 {
    f_op: crate::public_types::S_cbadf5f0e598a144ec96a711db741c6f756228e41c19ea080e44e5e730e80163,
    f_timeoutMs: f64,
}
impl Z_N_SharedTextureHostRequest_2 {
    pub fn new(f_op: crate::public_types::S_cbadf5f0e598a144ec96a711db741c6f756228e41c19ea080e44e5e730e80163, f_timeoutMs: f64)->Self{Self{f_op, f_timeoutMs}}
    pub fn f_op(&self)->&crate::public_types::S_cbadf5f0e598a144ec96a711db741c6f756228e41c19ea080e44e5e730e80163{&self.f_op}
    pub fn f_timeoutMs(&self)->&f64{&self.f_timeoutMs}
}

#[derive(Clone)] pub enum U_SharedTextureHostRequest_0 { V0(crate::public_types::port_types_b1342d00b156::N_SharedTextureHostRequest_1), V1(crate::public_types::port_types_b1342d00b156::N_SharedTextureHostRequest_2) }

pub enum R_U_SharedTextureHostRequest_0 { V0(super::Snapshot<crate::public_types::port_types_b1342d00b156::Z_N_SharedTextureHostRequest_1>), V1(super::Snapshot<crate::public_types::port_types_b1342d00b156::Z_N_SharedTextureHostRequest_2>) }

pub type T_SharedTextureHostRequest = crate::public_types::port_types_b1342d00b156::U_SharedTextureHostRequest_0;

struct B_N_SharedTextureMainCapabilities_0 {
    identity: std::rc::Rc<()>,
    f_addon: crate::wire::WireText,
}
#[derive(Clone)] pub struct N_SharedTextureMainCapabilities_0(std::rc::Rc<std::cell::RefCell<B_N_SharedTextureMainCapabilities_0>>);
impl N_SharedTextureMainCapabilities_0 {
    pub fn new(f_addon: crate::wire::WireText)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_SharedTextureMainCapabilities_0{identity: std::rc::Rc::new(()), f_addon})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_addon(&self)->crate::wire::WireText{self.0.borrow().f_addon.clone()}
    pub fn set_f_addon(&self,value:crate::wire::WireText){self.0.borrow_mut().f_addon=value;}
}
pub struct Z_N_SharedTextureMainCapabilities_0 {
    f_addon: crate::wire::WireText,
}
impl Z_N_SharedTextureMainCapabilities_0 {
    pub fn new(f_addon: crate::wire::WireText)->Self{Self{f_addon}}
    pub fn f_addon(&self)->&crate::wire::WireText{&self.f_addon}
}

struct B_N_SharedTextureMainCapabilities_1 {
    identity: std::rc::Rc<()>,
    f_endpoint: crate::wire::WireText,
}
#[derive(Clone)] pub struct N_SharedTextureMainCapabilities_1(std::rc::Rc<std::cell::RefCell<B_N_SharedTextureMainCapabilities_1>>);
impl N_SharedTextureMainCapabilities_1 {
    pub fn new(f_endpoint: crate::wire::WireText)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_SharedTextureMainCapabilities_1{identity: std::rc::Rc::new(()), f_endpoint})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_endpoint(&self)->crate::wire::WireText{self.0.borrow().f_endpoint.clone()}
    pub fn set_f_endpoint(&self,value:crate::wire::WireText){self.0.borrow_mut().f_endpoint=value;}
}
pub struct Z_N_SharedTextureMainCapabilities_1 {
    f_endpoint: crate::wire::WireText,
}
impl Z_N_SharedTextureMainCapabilities_1 {
    pub fn new(f_endpoint: crate::wire::WireText)->Self{Self{f_endpoint}}
    pub fn f_endpoint(&self)->&crate::wire::WireText{&self.f_endpoint}
}

struct D_SharedTextureMainCapabilities {
    identity: std::rc::Rc<()>,
    f_supported: bool,
    f_reason: super::MaybeMissing<crate::wire::WireText>,
    f_pid: f64,
    f_hop: super::MaybeMissing<crate::public_types::port_types_b1342d00b156::N_SharedTextureMainCapabilities_0>,
    f_ingress: super::MaybeMissing<crate::public_types::port_types_b1342d00b156::N_SharedTextureMainCapabilities_1>,
}
#[derive(Clone)] pub struct T_SharedTextureMainCapabilities(std::rc::Rc<std::cell::RefCell<D_SharedTextureMainCapabilities>>);
impl T_SharedTextureMainCapabilities {
    pub fn new(f_supported: bool, f_reason: super::MaybeMissing<crate::wire::WireText>, f_pid: f64, f_hop: super::MaybeMissing<crate::public_types::port_types_b1342d00b156::N_SharedTextureMainCapabilities_0>, f_ingress: super::MaybeMissing<crate::public_types::port_types_b1342d00b156::N_SharedTextureMainCapabilities_1>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_SharedTextureMainCapabilities{identity: std::rc::Rc::new(()), f_supported, f_reason, f_pid, f_hop, f_ingress})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_supported(&self)->bool{self.0.borrow().f_supported.clone()}
    pub fn set_f_supported(&self,value:bool){self.0.borrow_mut().f_supported=value;}
    pub fn f_reason(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_reason.clone()}
    pub fn set_f_reason(&self,value:super::MaybeMissing<crate::wire::WireText>){self.0.borrow_mut().f_reason=value;}
    pub fn f_pid(&self)->f64{self.0.borrow().f_pid.clone()}
    pub fn set_f_pid(&self,value:f64){self.0.borrow_mut().f_pid=value;}
    pub fn f_hop(&self)->super::MaybeMissing<crate::public_types::port_types_b1342d00b156::N_SharedTextureMainCapabilities_0>{self.0.borrow().f_hop.clone()}
    pub fn set_f_hop(&self,value:super::MaybeMissing<crate::public_types::port_types_b1342d00b156::N_SharedTextureMainCapabilities_0>){self.0.borrow_mut().f_hop=value;}
    pub fn f_ingress(&self)->super::MaybeMissing<crate::public_types::port_types_b1342d00b156::N_SharedTextureMainCapabilities_1>{self.0.borrow().f_ingress.clone()}
    pub fn set_f_ingress(&self,value:super::MaybeMissing<crate::public_types::port_types_b1342d00b156::N_SharedTextureMainCapabilities_1>){self.0.borrow_mut().f_ingress=value;}
}
pub struct F_SharedTextureMainCapabilities {
    f_supported: bool,
    f_reason: super::MaybeMissing<crate::wire::WireText>,
    f_pid: f64,
    f_hop: super::MaybeMissing<super::Snapshot<crate::public_types::port_types_b1342d00b156::Z_N_SharedTextureMainCapabilities_0>>,
    f_ingress: super::MaybeMissing<super::Snapshot<crate::public_types::port_types_b1342d00b156::Z_N_SharedTextureMainCapabilities_1>>,
}
impl F_SharedTextureMainCapabilities {
    pub fn new(f_supported: bool, f_reason: super::MaybeMissing<crate::wire::WireText>, f_pid: f64, f_hop: super::MaybeMissing<super::Snapshot<crate::public_types::port_types_b1342d00b156::Z_N_SharedTextureMainCapabilities_0>>, f_ingress: super::MaybeMissing<super::Snapshot<crate::public_types::port_types_b1342d00b156::Z_N_SharedTextureMainCapabilities_1>>)->Self{Self{f_supported, f_reason, f_pid, f_hop, f_ingress}}
    pub fn f_supported(&self)->&bool{&self.f_supported}
    pub fn f_reason(&self)->&super::MaybeMissing<crate::wire::WireText>{&self.f_reason}
    pub fn f_pid(&self)->&f64{&self.f_pid}
    pub fn f_hop(&self)->&super::MaybeMissing<super::Snapshot<crate::public_types::port_types_b1342d00b156::Z_N_SharedTextureMainCapabilities_0>>{&self.f_hop}
    pub fn f_ingress(&self)->&super::MaybeMissing<super::Snapshot<crate::public_types::port_types_b1342d00b156::Z_N_SharedTextureMainCapabilities_1>>{&self.f_ingress}
}

struct D_SharedTextureHostMessage {
    identity: std::rc::Rc<()>,
    f_type: crate::public_types::S_0f1189b9d4c740ee674b4610b58d9ad63bc610db5bf287c0932214165fa85a3a,
    f_requestId: f64,
    f_request: crate::public_types::port_types_b1342d00b156::T_SharedTextureHostRequest,
}
#[derive(Clone)] pub struct T_SharedTextureHostMessage(std::rc::Rc<std::cell::RefCell<D_SharedTextureHostMessage>>);
impl T_SharedTextureHostMessage {
    pub fn new(f_type: crate::public_types::S_0f1189b9d4c740ee674b4610b58d9ad63bc610db5bf287c0932214165fa85a3a, f_requestId: f64, f_request: crate::public_types::port_types_b1342d00b156::T_SharedTextureHostRequest)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_SharedTextureHostMessage{identity: std::rc::Rc::new(()), f_type, f_requestId, f_request})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_type(&self)->crate::public_types::S_0f1189b9d4c740ee674b4610b58d9ad63bc610db5bf287c0932214165fa85a3a{self.0.borrow().f_type.clone()}
    pub fn set_f_type(&self,value:crate::public_types::S_0f1189b9d4c740ee674b4610b58d9ad63bc610db5bf287c0932214165fa85a3a){self.0.borrow_mut().f_type=value;}
    pub fn f_requestId(&self)->f64{self.0.borrow().f_requestId.clone()}
    pub fn set_f_requestId(&self,value:f64){self.0.borrow_mut().f_requestId=value;}
    pub fn f_request(&self)->crate::public_types::port_types_b1342d00b156::T_SharedTextureHostRequest{self.0.borrow().f_request.clone()}
    pub fn set_f_request(&self,value:crate::public_types::port_types_b1342d00b156::T_SharedTextureHostRequest){self.0.borrow_mut().f_request=value;}
}
pub struct F_SharedTextureHostMessage {
    f_type: crate::public_types::S_0f1189b9d4c740ee674b4610b58d9ad63bc610db5bf287c0932214165fa85a3a,
    f_requestId: f64,
    f_request: crate::public_types::port_types_b1342d00b156::R_U_SharedTextureHostRequest_0,
}
impl F_SharedTextureHostMessage {
    pub fn new(f_type: crate::public_types::S_0f1189b9d4c740ee674b4610b58d9ad63bc610db5bf287c0932214165fa85a3a, f_requestId: f64, f_request: crate::public_types::port_types_b1342d00b156::R_U_SharedTextureHostRequest_0)->Self{Self{f_type, f_requestId, f_request}}
    pub fn f_type(&self)->&crate::public_types::S_0f1189b9d4c740ee674b4610b58d9ad63bc610db5bf287c0932214165fa85a3a{&self.f_type}
    pub fn f_requestId(&self)->&f64{&self.f_requestId}
    pub fn f_request(&self)->&crate::public_types::port_types_b1342d00b156::R_U_SharedTextureHostRequest_0{&self.f_request}
}

struct D_SharedTextureMainReply {
    identity: std::rc::Rc<()>,
    f_type: crate::public_types::S_0f1189b9d4c740ee674b4610b58d9ad63bc610db5bf287c0932214165fa85a3a,
    f_requestId: f64,
    f_value: super::MaybeMissing<super::Unknown>,
    f_error: super::MaybeMissing<crate::wire::WireText>,
}
#[derive(Clone)] pub struct T_SharedTextureMainReply(std::rc::Rc<std::cell::RefCell<D_SharedTextureMainReply>>);
impl T_SharedTextureMainReply {
    pub fn new(f_type: crate::public_types::S_0f1189b9d4c740ee674b4610b58d9ad63bc610db5bf287c0932214165fa85a3a, f_requestId: f64, f_value: super::MaybeMissing<super::Unknown>, f_error: super::MaybeMissing<crate::wire::WireText>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_SharedTextureMainReply{identity: std::rc::Rc::new(()), f_type, f_requestId, f_value, f_error})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_type(&self)->crate::public_types::S_0f1189b9d4c740ee674b4610b58d9ad63bc610db5bf287c0932214165fa85a3a{self.0.borrow().f_type.clone()}
    pub fn set_f_type(&self,value:crate::public_types::S_0f1189b9d4c740ee674b4610b58d9ad63bc610db5bf287c0932214165fa85a3a){self.0.borrow_mut().f_type=value;}
    pub fn f_requestId(&self)->f64{self.0.borrow().f_requestId.clone()}
    pub fn set_f_requestId(&self,value:f64){self.0.borrow_mut().f_requestId=value;}
    pub fn f_value(&self)->super::MaybeMissing<super::Unknown>{self.0.borrow().f_value.clone()}
    pub fn set_f_value(&self,value:super::MaybeMissing<super::Unknown>){self.0.borrow_mut().f_value=value;}
    pub fn f_error(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_error.clone()}
    pub fn set_f_error(&self,value:super::MaybeMissing<crate::wire::WireText>){self.0.borrow_mut().f_error=value;}
}


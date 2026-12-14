#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_ViewerCallRequest {
    identity: std::rc::Rc<()>,
    f_op: crate::public_types::S_4f2a91df1674ac67599f9835f2d43b0ca94e1e769f6a666ce448ae07ac1d94f7,
    f_path: crate::wire::WireText,
    f_body: super::Unknown,
}
#[derive(Clone)] pub struct T_ViewerCallRequest(std::rc::Rc<std::cell::RefCell<D_ViewerCallRequest>>);
impl T_ViewerCallRequest {
    pub fn new(f_op: crate::public_types::S_4f2a91df1674ac67599f9835f2d43b0ca94e1e769f6a666ce448ae07ac1d94f7, f_path: crate::wire::WireText, f_body: super::Unknown)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_ViewerCallRequest{identity: std::rc::Rc::new(()), f_op, f_path, f_body})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_op(&self)->crate::public_types::S_4f2a91df1674ac67599f9835f2d43b0ca94e1e769f6a666ce448ae07ac1d94f7{self.0.borrow().f_op.clone()}
    pub fn f_path(&self)->crate::wire::WireText{self.0.borrow().f_path.clone()}
    pub fn f_body(&self)->super::Unknown{self.0.borrow().f_body.clone()}
}

struct D_ViewerStreamOpenRequest {
    identity: std::rc::Rc<()>,
    f_op: crate::public_types::S_f548713923151a701eb38f193f66aa64b12651ce06bf09555f9cbde2d0e8815e,
    f_id: f64,
    f_endpoint: crate::wire::WireText,
    f_payload: super::Unknown,
}
#[derive(Clone)] pub struct T_ViewerStreamOpenRequest(std::rc::Rc<std::cell::RefCell<D_ViewerStreamOpenRequest>>);
impl T_ViewerStreamOpenRequest {
    pub fn new(f_op: crate::public_types::S_f548713923151a701eb38f193f66aa64b12651ce06bf09555f9cbde2d0e8815e, f_id: f64, f_endpoint: crate::wire::WireText, f_payload: super::Unknown)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_ViewerStreamOpenRequest{identity: std::rc::Rc::new(()), f_op, f_id, f_endpoint, f_payload})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_op(&self)->crate::public_types::S_f548713923151a701eb38f193f66aa64b12651ce06bf09555f9cbde2d0e8815e{self.0.borrow().f_op.clone()}
    pub fn f_id(&self)->f64{self.0.borrow().f_id.clone()}
    pub fn f_endpoint(&self)->crate::wire::WireText{self.0.borrow().f_endpoint.clone()}
    pub fn f_payload(&self)->super::Unknown{self.0.borrow().f_payload.clone()}
}

#[derive(Clone)] pub enum U_ViewerRequest_0 { V0(crate::public_types::port_viewer_channel_5b22db812a47::T_ViewerCallRequest), V1(crate::public_types::port_viewer_channel_5b22db812a47::T_ViewerStreamOpenRequest), V2(crate::public_types::port_viewer_channel_5b22db812a47::T_ViewerStreamNextRequest), V3(crate::public_types::port_viewer_channel_5b22db812a47::T_ViewerStreamCancelRequest), V4(crate::public_types::port_viewer_channel_5b22db812a47::T_ViewerAssetRequest) }

pub type T_ViewerRequest = crate::public_types::port_viewer_channel_5b22db812a47::U_ViewerRequest_0;

struct D_ViewerStreamNextRequest {
    identity: std::rc::Rc<()>,
    f_op: crate::public_types::S_fbec22a6285098947f4f42de2001699515202ab76e454bcc1e99d0a68bf9e129,
    f_id: f64,
}
#[derive(Clone)] pub struct T_ViewerStreamNextRequest(std::rc::Rc<std::cell::RefCell<D_ViewerStreamNextRequest>>);
impl T_ViewerStreamNextRequest {
    pub fn new(f_op: crate::public_types::S_fbec22a6285098947f4f42de2001699515202ab76e454bcc1e99d0a68bf9e129, f_id: f64)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_ViewerStreamNextRequest{identity: std::rc::Rc::new(()), f_op, f_id})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_op(&self)->crate::public_types::S_fbec22a6285098947f4f42de2001699515202ab76e454bcc1e99d0a68bf9e129{self.0.borrow().f_op.clone()}
    pub fn f_id(&self)->f64{self.0.borrow().f_id.clone()}
}
pub struct F_ViewerStreamNextRequest {
    f_op: crate::public_types::S_fbec22a6285098947f4f42de2001699515202ab76e454bcc1e99d0a68bf9e129,
    f_id: f64,
}
impl F_ViewerStreamNextRequest {
    pub fn new(f_op: crate::public_types::S_fbec22a6285098947f4f42de2001699515202ab76e454bcc1e99d0a68bf9e129, f_id: f64)->Self{Self{f_op, f_id}}
    pub fn f_op(&self)->&crate::public_types::S_fbec22a6285098947f4f42de2001699515202ab76e454bcc1e99d0a68bf9e129{&self.f_op}
    pub fn f_id(&self)->&f64{&self.f_id}
}

struct D_ViewerStreamCancelRequest {
    identity: std::rc::Rc<()>,
    f_op: crate::public_types::S_daf95caddbc5cad78870f8bce374dc97f1d195ca7c064ec0f3a8e441f73a01b2,
    f_id: f64,
}
#[derive(Clone)] pub struct T_ViewerStreamCancelRequest(std::rc::Rc<std::cell::RefCell<D_ViewerStreamCancelRequest>>);
impl T_ViewerStreamCancelRequest {
    pub fn new(f_op: crate::public_types::S_daf95caddbc5cad78870f8bce374dc97f1d195ca7c064ec0f3a8e441f73a01b2, f_id: f64)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_ViewerStreamCancelRequest{identity: std::rc::Rc::new(()), f_op, f_id})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_op(&self)->crate::public_types::S_daf95caddbc5cad78870f8bce374dc97f1d195ca7c064ec0f3a8e441f73a01b2{self.0.borrow().f_op.clone()}
    pub fn f_id(&self)->f64{self.0.borrow().f_id.clone()}
}
pub struct F_ViewerStreamCancelRequest {
    f_op: crate::public_types::S_daf95caddbc5cad78870f8bce374dc97f1d195ca7c064ec0f3a8e441f73a01b2,
    f_id: f64,
}
impl F_ViewerStreamCancelRequest {
    pub fn new(f_op: crate::public_types::S_daf95caddbc5cad78870f8bce374dc97f1d195ca7c064ec0f3a8e441f73a01b2, f_id: f64)->Self{Self{f_op, f_id}}
    pub fn f_op(&self)->&crate::public_types::S_daf95caddbc5cad78870f8bce374dc97f1d195ca7c064ec0f3a8e441f73a01b2{&self.f_op}
    pub fn f_id(&self)->&f64{&self.f_id}
}

struct D_ViewerAssetRequest {
    identity: std::rc::Rc<()>,
    f_op: crate::public_types::S_9e90ac9199a191a660777a223dcf8a88c13b00c4552899d7dc1d47d724b62a9f,
    f_path: crate::wire::WireText,
}
#[derive(Clone)] pub struct T_ViewerAssetRequest(std::rc::Rc<std::cell::RefCell<D_ViewerAssetRequest>>);
impl T_ViewerAssetRequest {
    pub fn new(f_op: crate::public_types::S_9e90ac9199a191a660777a223dcf8a88c13b00c4552899d7dc1d47d724b62a9f, f_path: crate::wire::WireText)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_ViewerAssetRequest{identity: std::rc::Rc::new(()), f_op, f_path})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_op(&self)->crate::public_types::S_9e90ac9199a191a660777a223dcf8a88c13b00c4552899d7dc1d47d724b62a9f{self.0.borrow().f_op.clone()}
    pub fn f_path(&self)->crate::wire::WireText{self.0.borrow().f_path.clone()}
}
pub struct F_ViewerAssetRequest {
    f_op: crate::public_types::S_9e90ac9199a191a660777a223dcf8a88c13b00c4552899d7dc1d47d724b62a9f,
    f_path: crate::wire::WireText,
}
impl F_ViewerAssetRequest {
    pub fn new(f_op: crate::public_types::S_9e90ac9199a191a660777a223dcf8a88c13b00c4552899d7dc1d47d724b62a9f, f_path: crate::wire::WireText)->Self{Self{f_op, f_path}}
    pub fn f_op(&self)->&crate::public_types::S_9e90ac9199a191a660777a223dcf8a88c13b00c4552899d7dc1d47d724b62a9f{&self.f_op}
    pub fn f_path(&self)->&crate::wire::WireText{&self.f_path}
}

struct D_ViewerAnswer {
    identity: std::rc::Rc<()>,
    f_status: f64,
    f_body: super::Unknown,
}
#[derive(Clone)] pub struct T_ViewerAnswer(std::rc::Rc<std::cell::RefCell<D_ViewerAnswer>>);
impl T_ViewerAnswer {
    pub fn new(f_status: f64, f_body: super::Unknown)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_ViewerAnswer{identity: std::rc::Rc::new(()), f_status, f_body})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_status(&self)->f64{self.0.borrow().f_status.clone()}
    pub fn f_body(&self)->super::Unknown{self.0.borrow().f_body.clone()}
}


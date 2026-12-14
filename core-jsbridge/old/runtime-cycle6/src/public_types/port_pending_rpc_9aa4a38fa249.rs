#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_PendingRequest<P_0: Clone> {
    identity: std::rc::Rc<()>,
    f_token: crate::brands::port_tunnel_protocol_ef7581a6b8cd::T_TunnelRequestToken,
    f_shareId: crate::wire::WireText,
    f_id: f64,
    f_owner: P_0,
    f_since: f64,
}
#[derive(Clone)] pub struct T_PendingRequest<P_0: Clone>(std::rc::Rc<std::cell::RefCell<D_PendingRequest<P_0>>>);
impl<P_0: Clone> T_PendingRequest<P_0> {
    pub fn new(f_token: crate::brands::port_tunnel_protocol_ef7581a6b8cd::T_TunnelRequestToken, f_shareId: crate::wire::WireText, f_id: f64, f_owner: P_0, f_since: f64)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_PendingRequest{identity: std::rc::Rc::new(()), f_token, f_shareId, f_id, f_owner, f_since})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_token(&self)->crate::brands::port_tunnel_protocol_ef7581a6b8cd::T_TunnelRequestToken{self.0.borrow().f_token.clone()}
    pub fn f_shareId(&self)->crate::wire::WireText{self.0.borrow().f_shareId.clone()}
    pub fn f_id(&self)->f64{self.0.borrow().f_id.clone()}
    pub fn f_owner(&self)->P_0{self.0.borrow().f_owner.clone()}
    pub fn f_since(&self)->f64{self.0.borrow().f_since.clone()}
}


#![allow(non_snake_case,non_camel_case_types,dead_code)]

pub type T_ConnectionRpcEndpointMatcher = super::NativeCallable<super::Unknown, (crate::wire::WireText,), Vec<super::Unknown>, bool>;

struct D_ClientRequest {
    identity: std::rc::Rc<()>,
    f_type: crate::public_types::S_5e3cfaed57bafb4fee17910442ac3c68a8953ddd1fffcf557d522f1917b9f53c,
    f_rpcId: crate::public_types::port_rpc_6e9f813b52b8::T_RpcId,
    f_method: crate::wire::WireText,
    f_payload: super::Unknown,
}
#[derive(Clone)] pub struct T_ClientRequest(std::rc::Rc<std::cell::RefCell<D_ClientRequest>>);
impl T_ClientRequest {
    pub fn new(f_type: crate::public_types::S_5e3cfaed57bafb4fee17910442ac3c68a8953ddd1fffcf557d522f1917b9f53c, f_rpcId: crate::public_types::port_rpc_6e9f813b52b8::T_RpcId, f_method: crate::wire::WireText, f_payload: super::Unknown)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_ClientRequest{identity: std::rc::Rc::new(()), f_type, f_rpcId, f_method, f_payload})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_type(&self)->crate::public_types::S_5e3cfaed57bafb4fee17910442ac3c68a8953ddd1fffcf557d522f1917b9f53c{self.0.borrow().f_type.clone()}
    pub fn f_rpcId(&self)->crate::public_types::port_rpc_6e9f813b52b8::T_RpcId{self.0.borrow().f_rpcId.clone()}
    pub fn f_method(&self)->crate::wire::WireText{self.0.borrow().f_method.clone()}
    pub fn f_payload(&self)->super::Unknown{self.0.borrow().f_payload.clone()}
}

pub type T_RpcId = crate::brand::BrandedString<super::B_412eff458a469621db2b1eec34bfd8d08119f11548862d228dad79c3a478a4dc>;


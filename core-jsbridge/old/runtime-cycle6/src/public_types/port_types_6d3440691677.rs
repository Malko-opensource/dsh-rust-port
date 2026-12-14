#![allow(non_snake_case,non_camel_case_types,dead_code)]

pub type T_RemoteLoginId = crate::brand::BrandedString<super::B_adb3288497c4f4add9cd139b6b09fd8d512df23f601327b0f450aa3eab008317>;

struct D_RemoteLoginTicket {
    identity: std::rc::Rc<()>,
    f_id: crate::public_types::port_types_6d3440691677::T_RemoteLoginId,
    f_url: crate::wire::WireText,
    f_lifetimeMs: f64,
}
#[derive(Clone)] pub struct T_RemoteLoginTicket(std::rc::Rc<std::cell::RefCell<D_RemoteLoginTicket>>);
impl T_RemoteLoginTicket {
    pub fn new(f_id: crate::public_types::port_types_6d3440691677::T_RemoteLoginId, f_url: crate::wire::WireText, f_lifetimeMs: f64)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_RemoteLoginTicket{identity: std::rc::Rc::new(()), f_id, f_url, f_lifetimeMs})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_id(&self)->crate::public_types::port_types_6d3440691677::T_RemoteLoginId{self.0.borrow().f_id.clone()}
    pub fn f_url(&self)->crate::wire::WireText{self.0.borrow().f_url.clone()}
    pub fn f_lifetimeMs(&self)->f64{self.0.borrow().f_lifetimeMs.clone()}
}
pub struct F_RemoteLoginTicket {
    f_id: crate::public_types::port_types_6d3440691677::T_RemoteLoginId,
    f_url: crate::wire::WireText,
    f_lifetimeMs: f64,
}
impl F_RemoteLoginTicket {
    pub fn new(f_id: crate::public_types::port_types_6d3440691677::T_RemoteLoginId, f_url: crate::wire::WireText, f_lifetimeMs: f64)->Self{Self{f_id, f_url, f_lifetimeMs}}
    pub fn f_id(&self)->&crate::public_types::port_types_6d3440691677::T_RemoteLoginId{&self.f_id}
    pub fn f_url(&self)->&crate::wire::WireText{&self.f_url}
    pub fn f_lifetimeMs(&self)->&f64{&self.f_lifetimeMs}
}


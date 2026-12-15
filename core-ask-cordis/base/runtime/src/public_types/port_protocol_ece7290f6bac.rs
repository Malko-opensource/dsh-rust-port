#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_CdpRequest {
    identity: std::rc::Rc<()>,
    f_id: f64,
    f_method: crate::wire::WireText,
    f_params: super::ReadonlyDictionary<super::Unknown>,
}
#[derive(Clone)] pub struct T_CdpRequest(std::rc::Rc<std::cell::RefCell<D_CdpRequest>>);
impl T_CdpRequest {
    pub fn new(f_id: f64, f_method: crate::wire::WireText, f_params: super::ReadonlyDictionary<super::Unknown>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_CdpRequest{identity: std::rc::Rc::new(()), f_id, f_method, f_params})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_id(&self)->f64{self.0.borrow().f_id.clone()}
    pub fn f_method(&self)->crate::wire::WireText{self.0.borrow().f_method.clone()}
    pub fn f_params(&self)->super::ReadonlyDictionary<super::Unknown>{self.0.borrow().f_params.clone()}
}

struct D_CdpNotification {
    identity: std::rc::Rc<()>,
    f_method: crate::wire::WireText,
    f_params: super::ReadonlyDictionary<super::Unknown>,
}
#[derive(Clone)] pub struct T_CdpNotification(std::rc::Rc<std::cell::RefCell<D_CdpNotification>>);
impl T_CdpNotification {
    pub fn new(f_method: crate::wire::WireText, f_params: super::ReadonlyDictionary<super::Unknown>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_CdpNotification{identity: std::rc::Rc::new(()), f_method, f_params})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_method(&self)->crate::wire::WireText{self.0.borrow().f_method.clone()}
    pub fn f_params(&self)->super::ReadonlyDictionary<super::Unknown>{self.0.borrow().f_params.clone()}
}


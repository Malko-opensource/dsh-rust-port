#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_HarnessNotification {
    identity: std::rc::Rc<()>,
    f_method: crate::wire::WireText,
    f_params: super::Dictionary<super::Unknown>,
}
#[derive(Clone)] pub struct T_HarnessNotification(std::rc::Rc<std::cell::RefCell<D_HarnessNotification>>);
impl T_HarnessNotification {
    pub fn new(f_method: crate::wire::WireText, f_params: super::Dictionary<super::Unknown>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_HarnessNotification{identity: std::rc::Rc::new(()), f_method, f_params})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_method(&self)->crate::wire::WireText{self.0.borrow().f_method.clone()}
    pub fn set_f_method(&self,value:crate::wire::WireText){self.0.borrow_mut().f_method=value;}
    pub fn f_params(&self)->super::Dictionary<super::Unknown>{self.0.borrow().f_params.clone()}
    pub fn set_f_params(&self,value:super::Dictionary<super::Unknown>){self.0.borrow_mut().f_params=value;}
}

pub type T_NotificationFilter = super::NativeCallable<super::Unknown, (crate::public_types::port_types_ffd36aa1e0a0::T_HarnessNotification,), Vec<super::Unknown>, bool>;


#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_AccountNotificationsConfig {
    identity: std::rc::Rc<()>,
    f_notificationPollIntervalMs: super::Reader<super::M_get, f64>,
}
#[derive(Clone)] pub struct T_AccountNotificationsConfig(std::rc::Rc<std::cell::RefCell<D_AccountNotificationsConfig>>);
impl T_AccountNotificationsConfig {
    pub fn new(f_notificationPollIntervalMs: super::Reader<super::M_get, f64>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_AccountNotificationsConfig{identity: std::rc::Rc::new(()), f_notificationPollIntervalMs})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_notificationPollIntervalMs(&self)->super::Reader<super::M_get, f64>{self.0.borrow().f_notificationPollIntervalMs.clone()}
    pub fn set_f_notificationPollIntervalMs(&self,value:super::Reader<super::M_get, f64>){self.0.borrow_mut().f_notificationPollIntervalMs=value;}
}


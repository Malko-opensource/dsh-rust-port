#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_ConversationConfig {
    identity: std::rc::Rc<()>,
    f_busyEnter: super::Reader<super::M_get, crate::contracts::port_submission_settings_018c89ce1b98::T_BusyEnterBehavior>,
    f_maxConcurrentFileUploads: super::Reader<super::M_get, f64>,
}
#[derive(Clone)] pub struct T_ConversationConfig(std::rc::Rc<std::cell::RefCell<D_ConversationConfig>>);
impl T_ConversationConfig {
    pub fn new(f_busyEnter: super::Reader<super::M_get, crate::contracts::port_submission_settings_018c89ce1b98::T_BusyEnterBehavior>, f_maxConcurrentFileUploads: super::Reader<super::M_get, f64>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_ConversationConfig{identity: std::rc::Rc::new(()), f_busyEnter, f_maxConcurrentFileUploads})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_busyEnter(&self)->super::Reader<super::M_get, crate::contracts::port_submission_settings_018c89ce1b98::T_BusyEnterBehavior>{self.0.borrow().f_busyEnter.clone()}
    pub fn set_f_busyEnter(&self,value:super::Reader<super::M_get, crate::contracts::port_submission_settings_018c89ce1b98::T_BusyEnterBehavior>){self.0.borrow_mut().f_busyEnter=value;}
    pub fn f_maxConcurrentFileUploads(&self)->super::Reader<super::M_get, f64>{self.0.borrow().f_maxConcurrentFileUploads.clone()}
    pub fn set_f_maxConcurrentFileUploads(&self,value:super::Reader<super::M_get, f64>){self.0.borrow_mut().f_maxConcurrentFileUploads=value;}
}


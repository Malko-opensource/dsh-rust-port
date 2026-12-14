#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_ShortcutsConfig {
    identity: std::rc::Rc<()>,
    f_stopSequenceMs: super::Reader<super::M_get, f64>,
}
#[derive(Clone)] pub struct T_ShortcutsConfig(std::rc::Rc<std::cell::RefCell<D_ShortcutsConfig>>);
impl T_ShortcutsConfig {
    pub fn new(f_stopSequenceMs: super::Reader<super::M_get, f64>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_ShortcutsConfig{identity: std::rc::Rc::new(()), f_stopSequenceMs})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_stopSequenceMs(&self)->super::Reader<super::M_get, f64>{self.0.borrow().f_stopSequenceMs.clone()}
    pub fn set_f_stopSequenceMs(&self,value:super::Reader<super::M_get, f64>){self.0.borrow_mut().f_stopSequenceMs=value;}
}


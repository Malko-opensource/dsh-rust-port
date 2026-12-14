#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_Config {
    identity: std::rc::Rc<()>,
    f_retainOnArchive: super::Reader<super::M_get, bool>,
    f_directory: super::MaybeMissing<crate::wire::WireText>,
    f_namePrefix: super::MaybeMissing<crate::wire::WireText>,
    f_gitCommand: super::MaybeMissing<crate::wire::WireText>,
    f_nodeCommand: super::MaybeMissing<crate::wire::WireText>,
    f_timeoutMs: super::MaybeMissing<f64>,
    f_graceMs: super::MaybeMissing<f64>,
    f_maxOutputBytes: super::MaybeMissing<f64>,
}
#[derive(Clone)] pub struct T_Config(std::rc::Rc<std::cell::RefCell<D_Config>>);
impl T_Config {
    pub fn new(f_retainOnArchive: super::Reader<super::M_get, bool>, f_directory: super::MaybeMissing<crate::wire::WireText>, f_namePrefix: super::MaybeMissing<crate::wire::WireText>, f_gitCommand: super::MaybeMissing<crate::wire::WireText>, f_nodeCommand: super::MaybeMissing<crate::wire::WireText>, f_timeoutMs: super::MaybeMissing<f64>, f_graceMs: super::MaybeMissing<f64>, f_maxOutputBytes: super::MaybeMissing<f64>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_Config{identity: std::rc::Rc::new(()), f_retainOnArchive, f_directory, f_namePrefix, f_gitCommand, f_nodeCommand, f_timeoutMs, f_graceMs, f_maxOutputBytes})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_retainOnArchive(&self)->super::Reader<super::M_get, bool>{self.0.borrow().f_retainOnArchive.clone()}
    pub fn set_f_retainOnArchive(&self,value:super::Reader<super::M_get, bool>){self.0.borrow_mut().f_retainOnArchive=value;}
    pub fn f_directory(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_directory.clone()}
    pub fn set_f_directory(&self,value:super::MaybeMissing<crate::wire::WireText>){self.0.borrow_mut().f_directory=value;}
    pub fn f_namePrefix(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_namePrefix.clone()}
    pub fn set_f_namePrefix(&self,value:super::MaybeMissing<crate::wire::WireText>){self.0.borrow_mut().f_namePrefix=value;}
    pub fn f_gitCommand(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_gitCommand.clone()}
    pub fn set_f_gitCommand(&self,value:super::MaybeMissing<crate::wire::WireText>){self.0.borrow_mut().f_gitCommand=value;}
    pub fn f_nodeCommand(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_nodeCommand.clone()}
    pub fn set_f_nodeCommand(&self,value:super::MaybeMissing<crate::wire::WireText>){self.0.borrow_mut().f_nodeCommand=value;}
    pub fn f_timeoutMs(&self)->super::MaybeMissing<f64>{self.0.borrow().f_timeoutMs.clone()}
    pub fn set_f_timeoutMs(&self,value:super::MaybeMissing<f64>){self.0.borrow_mut().f_timeoutMs=value;}
    pub fn f_graceMs(&self)->super::MaybeMissing<f64>{self.0.borrow().f_graceMs.clone()}
    pub fn set_f_graceMs(&self,value:super::MaybeMissing<f64>){self.0.borrow_mut().f_graceMs=value;}
    pub fn f_maxOutputBytes(&self)->super::MaybeMissing<f64>{self.0.borrow().f_maxOutputBytes.clone()}
    pub fn set_f_maxOutputBytes(&self,value:super::MaybeMissing<f64>){self.0.borrow_mut().f_maxOutputBytes=value;}
}


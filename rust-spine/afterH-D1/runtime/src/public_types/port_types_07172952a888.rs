#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_OfficeLimits {
    identity: std::rc::Rc<()>,
    f_maxCachedEntries: f64,
    f_maxCachedBytes: f64,
    f_maxPending: f64,
    f_maxReaders: f64,
}
#[derive(Clone)] pub struct T_OfficeLimits(std::rc::Rc<std::cell::RefCell<D_OfficeLimits>>);
impl T_OfficeLimits {
    pub fn new(f_maxCachedEntries: f64, f_maxCachedBytes: f64, f_maxPending: f64, f_maxReaders: f64)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_OfficeLimits{identity: std::rc::Rc::new(()), f_maxCachedEntries, f_maxCachedBytes, f_maxPending, f_maxReaders})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_maxCachedEntries(&self)->f64{self.0.borrow().f_maxCachedEntries.clone()}
    pub fn set_f_maxCachedEntries(&self,value:f64){self.0.borrow_mut().f_maxCachedEntries=value;}
    pub fn f_maxCachedBytes(&self)->f64{self.0.borrow().f_maxCachedBytes.clone()}
    pub fn set_f_maxCachedBytes(&self,value:f64){self.0.borrow_mut().f_maxCachedBytes=value;}
    pub fn f_maxPending(&self)->f64{self.0.borrow().f_maxPending.clone()}
    pub fn set_f_maxPending(&self,value:f64){self.0.borrow_mut().f_maxPending=value;}
    pub fn f_maxReaders(&self)->f64{self.0.borrow().f_maxReaders.clone()}
    pub fn set_f_maxReaders(&self,value:f64){self.0.borrow_mut().f_maxReaders=value;}
}
pub struct F_OfficeLimits {
    f_maxCachedEntries: f64,
    f_maxCachedBytes: f64,
    f_maxPending: f64,
    f_maxReaders: f64,
}
impl F_OfficeLimits {
    pub fn new(f_maxCachedEntries: f64, f_maxCachedBytes: f64, f_maxPending: f64, f_maxReaders: f64)->Self{Self{f_maxCachedEntries, f_maxCachedBytes, f_maxPending, f_maxReaders}}
    pub fn f_maxCachedEntries(&self)->&f64{&self.f_maxCachedEntries}
    pub fn f_maxCachedBytes(&self)->&f64{&self.f_maxCachedBytes}
    pub fn f_maxPending(&self)->&f64{&self.f_maxPending}
    pub fn f_maxReaders(&self)->&f64{&self.f_maxReaders}
}

struct D_ExcelLimits {
    identity: std::rc::Rc<()>,
    f_maxBytes: f64,
    f_maxCells: f64,
    f_timeoutMs: f64,
}
#[derive(Clone)] pub struct T_ExcelLimits(std::rc::Rc<std::cell::RefCell<D_ExcelLimits>>);
impl T_ExcelLimits {
    pub fn new(f_maxBytes: f64, f_maxCells: f64, f_timeoutMs: f64)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_ExcelLimits{identity: std::rc::Rc::new(()), f_maxBytes, f_maxCells, f_timeoutMs})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_maxBytes(&self)->f64{self.0.borrow().f_maxBytes.clone()}
    pub fn set_f_maxBytes(&self,value:f64){self.0.borrow_mut().f_maxBytes=value;}
    pub fn f_maxCells(&self)->f64{self.0.borrow().f_maxCells.clone()}
    pub fn set_f_maxCells(&self,value:f64){self.0.borrow_mut().f_maxCells=value;}
    pub fn f_timeoutMs(&self)->f64{self.0.borrow().f_timeoutMs.clone()}
    pub fn set_f_timeoutMs(&self,value:f64){self.0.borrow_mut().f_timeoutMs=value;}
}
pub struct F_ExcelLimits {
    f_maxBytes: f64,
    f_maxCells: f64,
    f_timeoutMs: f64,
}
impl F_ExcelLimits {
    pub fn new(f_maxBytes: f64, f_maxCells: f64, f_timeoutMs: f64)->Self{Self{f_maxBytes, f_maxCells, f_timeoutMs}}
    pub fn f_maxBytes(&self)->&f64{&self.f_maxBytes}
    pub fn f_maxCells(&self)->&f64{&self.f_maxCells}
    pub fn f_timeoutMs(&self)->&f64{&self.f_timeoutMs}
}

struct D_DocumentPreviewConfig {
    identity: std::rc::Rc<()>,
    f_office: super::Reader<super::M_get, super::Snapshot<crate::public_types::port_types_07172952a888::F_OfficeLimits>>,
    f_excel: super::Reader<super::M_get, super::Snapshot<crate::public_types::port_types_07172952a888::F_ExcelLimits>>,
}
#[derive(Clone)] pub struct T_DocumentPreviewConfig(std::rc::Rc<std::cell::RefCell<D_DocumentPreviewConfig>>);
impl T_DocumentPreviewConfig {
    pub fn new(f_office: super::Reader<super::M_get, super::Snapshot<crate::public_types::port_types_07172952a888::F_OfficeLimits>>, f_excel: super::Reader<super::M_get, super::Snapshot<crate::public_types::port_types_07172952a888::F_ExcelLimits>>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_DocumentPreviewConfig{identity: std::rc::Rc::new(()), f_office, f_excel})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_office(&self)->super::Reader<super::M_get, super::Snapshot<crate::public_types::port_types_07172952a888::F_OfficeLimits>>{self.0.borrow().f_office.clone()}
    pub fn set_f_office(&self,value:super::Reader<super::M_get, super::Snapshot<crate::public_types::port_types_07172952a888::F_OfficeLimits>>){self.0.borrow_mut().f_office=value;}
    pub fn f_excel(&self)->super::Reader<super::M_get, super::Snapshot<crate::public_types::port_types_07172952a888::F_ExcelLimits>>{self.0.borrow().f_excel.clone()}
    pub fn set_f_excel(&self,value:super::Reader<super::M_get, super::Snapshot<crate::public_types::port_types_07172952a888::F_ExcelLimits>>){self.0.borrow_mut().f_excel=value;}
}


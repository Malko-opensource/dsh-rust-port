#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct B_N_Source_1 {
    identity: std::rc::Rc<()>,
    f_kind: crate::public_types::S_eb7aa3a98be56e31d18ef2402fc3db511971f8ca5bf8bab2b80ad81af8ca2b58,
    f_line: crate::wire::WireText,
    f_name: crate::wire::WireText,
}
#[derive(Clone)] pub struct N_Source_1(std::rc::Rc<std::cell::RefCell<B_N_Source_1>>);
impl N_Source_1 {
    pub fn new(f_kind: crate::public_types::S_eb7aa3a98be56e31d18ef2402fc3db511971f8ca5bf8bab2b80ad81af8ca2b58, f_line: crate::wire::WireText, f_name: crate::wire::WireText)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_Source_1{identity: std::rc::Rc::new(()), f_kind, f_line, f_name})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_kind(&self)->crate::public_types::S_eb7aa3a98be56e31d18ef2402fc3db511971f8ca5bf8bab2b80ad81af8ca2b58{self.0.borrow().f_kind.clone()}
    pub fn f_line(&self)->crate::wire::WireText{self.0.borrow().f_line.clone()}
    pub fn f_name(&self)->crate::wire::WireText{self.0.borrow().f_name.clone()}
}
pub struct Z_N_Source_1 {
    f_kind: crate::public_types::S_eb7aa3a98be56e31d18ef2402fc3db511971f8ca5bf8bab2b80ad81af8ca2b58,
    f_line: crate::wire::WireText,
    f_name: crate::wire::WireText,
}
impl Z_N_Source_1 {
    pub fn new(f_kind: crate::public_types::S_eb7aa3a98be56e31d18ef2402fc3db511971f8ca5bf8bab2b80ad81af8ca2b58, f_line: crate::wire::WireText, f_name: crate::wire::WireText)->Self{Self{f_kind, f_line, f_name}}
    pub fn f_kind(&self)->&crate::public_types::S_eb7aa3a98be56e31d18ef2402fc3db511971f8ca5bf8bab2b80ad81af8ca2b58{&self.f_kind}
    pub fn f_line(&self)->&crate::wire::WireText{&self.f_line}
    pub fn f_name(&self)->&crate::wire::WireText{&self.f_name}
}

struct B_N_Source_2 {
    identity: std::rc::Rc<()>,
    f_kind: crate::public_types::S_8edd9f9a2f1953f1f0c9a70cdc501b339f79401f0e94f893f41e0146ae997428,
    f_line: crate::wire::WireText,
    f_url: crate::wire::WireText,
}
#[derive(Clone)] pub struct N_Source_2(std::rc::Rc<std::cell::RefCell<B_N_Source_2>>);
impl N_Source_2 {
    pub fn new(f_kind: crate::public_types::S_8edd9f9a2f1953f1f0c9a70cdc501b339f79401f0e94f893f41e0146ae997428, f_line: crate::wire::WireText, f_url: crate::wire::WireText)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_Source_2{identity: std::rc::Rc::new(()), f_kind, f_line, f_url})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_kind(&self)->crate::public_types::S_8edd9f9a2f1953f1f0c9a70cdc501b339f79401f0e94f893f41e0146ae997428{self.0.borrow().f_kind.clone()}
    pub fn f_line(&self)->crate::wire::WireText{self.0.borrow().f_line.clone()}
    pub fn f_url(&self)->crate::wire::WireText{self.0.borrow().f_url.clone()}
}
pub struct Z_N_Source_2 {
    f_kind: crate::public_types::S_8edd9f9a2f1953f1f0c9a70cdc501b339f79401f0e94f893f41e0146ae997428,
    f_line: crate::wire::WireText,
    f_url: crate::wire::WireText,
}
impl Z_N_Source_2 {
    pub fn new(f_kind: crate::public_types::S_8edd9f9a2f1953f1f0c9a70cdc501b339f79401f0e94f893f41e0146ae997428, f_line: crate::wire::WireText, f_url: crate::wire::WireText)->Self{Self{f_kind, f_line, f_url}}
    pub fn f_kind(&self)->&crate::public_types::S_8edd9f9a2f1953f1f0c9a70cdc501b339f79401f0e94f893f41e0146ae997428{&self.f_kind}
    pub fn f_line(&self)->&crate::wire::WireText{&self.f_line}
    pub fn f_url(&self)->&crate::wire::WireText{&self.f_url}
}

#[derive(Clone)] pub enum U_Source_0 { V0(crate::public_types::port_sources_9ecdc296998a::N_Source_1), V1(crate::public_types::port_sources_9ecdc296998a::N_Source_2) }

pub enum R_U_Source_0 { V0(super::Snapshot<crate::public_types::port_sources_9ecdc296998a::Z_N_Source_1>), V1(super::Snapshot<crate::public_types::port_sources_9ecdc296998a::Z_N_Source_2>) }

pub type T_Source = crate::public_types::port_sources_9ecdc296998a::U_Source_0;


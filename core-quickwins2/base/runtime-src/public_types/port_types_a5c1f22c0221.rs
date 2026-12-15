#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct B_N_VfsReadOptions_1 {
    identity: std::rc::Rc<()>,
    f_encoding: super::MaybeMissing<super::Nullable<crate::contracts::port_types_a5c1f22c0221::T_VfsEncoding>>,
}
#[derive(Clone)] pub struct N_VfsReadOptions_1(std::rc::Rc<std::cell::RefCell<B_N_VfsReadOptions_1>>);
impl N_VfsReadOptions_1 {
    pub fn new(f_encoding: super::MaybeMissing<super::Nullable<crate::contracts::port_types_a5c1f22c0221::T_VfsEncoding>>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_VfsReadOptions_1{identity: std::rc::Rc::new(()), f_encoding})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_encoding(&self)->super::MaybeMissing<super::Nullable<crate::contracts::port_types_a5c1f22c0221::T_VfsEncoding>>{self.0.borrow().f_encoding.clone()}
    pub fn set_f_encoding(&self,value:super::MaybeMissing<super::Nullable<crate::contracts::port_types_a5c1f22c0221::T_VfsEncoding>>){self.0.borrow_mut().f_encoding=value;}
}
pub struct Z_N_VfsReadOptions_1 {
    f_encoding: super::MaybeMissing<super::Nullable<crate::contracts::port_types_a5c1f22c0221::T_VfsEncoding>>,
}
impl Z_N_VfsReadOptions_1 {
    pub fn new(f_encoding: super::MaybeMissing<super::Nullable<crate::contracts::port_types_a5c1f22c0221::T_VfsEncoding>>)->Self{Self{f_encoding}}
    pub fn f_encoding(&self)->&super::MaybeMissing<super::Nullable<crate::contracts::port_types_a5c1f22c0221::T_VfsEncoding>>{&self.f_encoding}
}

#[derive(Clone)] pub enum U_VfsReadOptions_0 { V0(crate::public_types::S_76f76ed1ae3f9f0776da3554461fcf7aa9f10029bff519e5f8db681783a9e8e5), V1(crate::public_types::S_d31ead649970149dfa3724ceba49c065843f888f8d815a3c60a663ddf832356b), V2(crate::public_types::port_types_a5c1f22c0221::N_VfsReadOptions_1) }

pub enum R_U_VfsReadOptions_0 { V0(crate::public_types::S_76f76ed1ae3f9f0776da3554461fcf7aa9f10029bff519e5f8db681783a9e8e5), V1(crate::public_types::S_d31ead649970149dfa3724ceba49c065843f888f8d815a3c60a663ddf832356b), V2(super::Snapshot<crate::public_types::port_types_a5c1f22c0221::Z_N_VfsReadOptions_1>) }

pub type T_VfsReadOptions = super::MaybeUndefined<super::Nullable<crate::public_types::port_types_a5c1f22c0221::U_VfsReadOptions_0>>;


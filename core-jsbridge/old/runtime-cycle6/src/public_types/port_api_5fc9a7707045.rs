#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct B_N_ApiResult_1 {
    identity: std::rc::Rc<()>,
    f_ok: crate::wire::LiteralBool<true>,
    f_body: super::Unknown,
}
#[derive(Clone)] pub struct N_ApiResult_1(std::rc::Rc<std::cell::RefCell<B_N_ApiResult_1>>);
impl N_ApiResult_1 {
    pub fn new(f_ok: crate::wire::LiteralBool<true>, f_body: super::Unknown)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_ApiResult_1{identity: std::rc::Rc::new(()), f_ok, f_body})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_ok(&self)->crate::wire::LiteralBool<true>{self.0.borrow().f_ok.clone()}
    pub fn f_body(&self)->super::Unknown{self.0.borrow().f_body.clone()}
}

struct B_N_ApiResult_2 {
    identity: std::rc::Rc<()>,
    f_ok: crate::wire::LiteralBool<false>,
    f_failure: crate::public_types::port_types_38b7658d735e::T_ForgeFailure,
}
#[derive(Clone)] pub struct N_ApiResult_2(std::rc::Rc<std::cell::RefCell<B_N_ApiResult_2>>);
impl N_ApiResult_2 {
    pub fn new(f_ok: crate::wire::LiteralBool<false>, f_failure: crate::public_types::port_types_38b7658d735e::T_ForgeFailure)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_ApiResult_2{identity: std::rc::Rc::new(()), f_ok, f_failure})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_ok(&self)->crate::wire::LiteralBool<false>{self.0.borrow().f_ok.clone()}
    pub fn f_failure(&self)->crate::public_types::port_types_38b7658d735e::T_ForgeFailure{self.0.borrow().f_failure.clone()}
}
pub struct Z_N_ApiResult_2 {
    f_ok: crate::wire::LiteralBool<false>,
    f_failure: super::Snapshot<crate::public_types::port_types_38b7658d735e::F_ForgeFailure>,
}
impl Z_N_ApiResult_2 {
    pub fn new(f_ok: crate::wire::LiteralBool<false>, f_failure: super::Snapshot<crate::public_types::port_types_38b7658d735e::F_ForgeFailure>)->Self{Self{f_ok, f_failure}}
    pub fn f_ok(&self)->&crate::wire::LiteralBool<false>{&self.f_ok}
    pub fn f_failure(&self)->&super::Snapshot<crate::public_types::port_types_38b7658d735e::F_ForgeFailure>{&self.f_failure}
}

#[derive(Clone)] pub enum U_ApiResult_0 { V0(crate::public_types::port_api_5fc9a7707045::N_ApiResult_1), V1(crate::public_types::port_api_5fc9a7707045::N_ApiResult_2) }

pub type T_ApiResult = crate::public_types::port_api_5fc9a7707045::U_ApiResult_0;

struct B_N_WriteResult_1 {
    identity: std::rc::Rc<()>,
    f_ok: crate::wire::LiteralBool<true>,
    f_body: super::Unknown,
}
#[derive(Clone)] pub struct N_WriteResult_1(std::rc::Rc<std::cell::RefCell<B_N_WriteResult_1>>);
impl N_WriteResult_1 {
    pub fn new(f_ok: crate::wire::LiteralBool<true>, f_body: super::Unknown)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_WriteResult_1{identity: std::rc::Rc::new(()), f_ok, f_body})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_ok(&self)->crate::wire::LiteralBool<true>{self.0.borrow().f_ok.clone()}
    pub fn f_body(&self)->super::Unknown{self.0.borrow().f_body.clone()}
}

struct B_N_WriteResult_2 {
    identity: std::rc::Rc<()>,
    f_ok: crate::wire::LiteralBool<false>,
    f_status: super::Nullable<f64>,
    f_body: super::Unknown,
    f_failure: crate::public_types::port_types_38b7658d735e::T_ForgeActionFailure,
}
#[derive(Clone)] pub struct N_WriteResult_2(std::rc::Rc<std::cell::RefCell<B_N_WriteResult_2>>);
impl N_WriteResult_2 {
    pub fn new(f_ok: crate::wire::LiteralBool<false>, f_status: super::Nullable<f64>, f_body: super::Unknown, f_failure: crate::public_types::port_types_38b7658d735e::T_ForgeActionFailure)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_WriteResult_2{identity: std::rc::Rc::new(()), f_ok, f_status, f_body, f_failure})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_ok(&self)->crate::wire::LiteralBool<false>{self.0.borrow().f_ok.clone()}
    pub fn f_status(&self)->super::Nullable<f64>{self.0.borrow().f_status.clone()}
    pub fn f_body(&self)->super::Unknown{self.0.borrow().f_body.clone()}
    pub fn f_failure(&self)->crate::public_types::port_types_38b7658d735e::T_ForgeActionFailure{self.0.borrow().f_failure.clone()}
}

#[derive(Clone)] pub enum U_WriteResult_0 { V0(crate::public_types::port_api_5fc9a7707045::N_WriteResult_1), V1(crate::public_types::port_api_5fc9a7707045::N_WriteResult_2) }

pub type T_WriteResult = crate::public_types::port_api_5fc9a7707045::U_WriteResult_0;


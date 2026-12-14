#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct B_N_PageResult_1<P_0: Clone> {
    identity: std::rc::Rc<()>,
    f_ok: crate::wire::LiteralBool<true>,
    f_page: P_0,
}
#[derive(Clone)] pub struct N_PageResult_1<P_0: Clone>(std::rc::Rc<std::cell::RefCell<B_N_PageResult_1<P_0>>>);
impl<P_0: Clone> N_PageResult_1<P_0> {
    pub fn new(f_ok: crate::wire::LiteralBool<true>, f_page: P_0)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_PageResult_1{identity: std::rc::Rc::new(()), f_ok, f_page})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_ok(&self)->crate::wire::LiteralBool<true>{self.0.borrow().f_ok.clone()}
    pub fn f_page(&self)->P_0{self.0.borrow().f_page.clone()}
}

struct B_N_PageResult_2 {
    identity: std::rc::Rc<()>,
    f_ok: crate::wire::LiteralBool<false>,
    f_failure: crate::public_types::port_types_38b7658d735e::T_ForgeFailure,
}
#[derive(Clone)] pub struct N_PageResult_2(std::rc::Rc<std::cell::RefCell<B_N_PageResult_2>>);
impl N_PageResult_2 {
    pub fn new(f_ok: crate::wire::LiteralBool<false>, f_failure: crate::public_types::port_types_38b7658d735e::T_ForgeFailure)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_PageResult_2{identity: std::rc::Rc::new(()), f_ok, f_failure})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_ok(&self)->crate::wire::LiteralBool<false>{self.0.borrow().f_ok.clone()}
    pub fn f_failure(&self)->crate::public_types::port_types_38b7658d735e::T_ForgeFailure{self.0.borrow().f_failure.clone()}
}
pub struct Z_N_PageResult_2 {
    f_ok: crate::wire::LiteralBool<false>,
    f_failure: super::Snapshot<crate::public_types::port_types_38b7658d735e::F_ForgeFailure>,
}
impl Z_N_PageResult_2 {
    pub fn new(f_ok: crate::wire::LiteralBool<false>, f_failure: super::Snapshot<crate::public_types::port_types_38b7658d735e::F_ForgeFailure>)->Self{Self{f_ok, f_failure}}
    pub fn f_ok(&self)->&crate::wire::LiteralBool<false>{&self.f_ok}
    pub fn f_failure(&self)->&super::Snapshot<crate::public_types::port_types_38b7658d735e::F_ForgeFailure>{&self.f_failure}
}

#[derive(Clone)] pub enum U_PageResult_0<P_0: Clone> { V0(crate::public_types::port_graphql_35547a5da2bb::N_PageResult_1<P_0>), V1(crate::public_types::port_graphql_35547a5da2bb::N_PageResult_2) }

pub struct A_PageResult<P_0: Clone>(std::marker::PhantomData<fn()->(P_0,)>);
pub trait Y_PageResult { type Output; }
impl<P_0: Clone> Y_PageResult for A_PageResult<P_0> {type Output=crate::public_types::port_graphql_35547a5da2bb::U_PageResult_0<P_0>;}
pub type T_PageResult<P_0> = <A_PageResult<P_0> as Y_PageResult>::Output;


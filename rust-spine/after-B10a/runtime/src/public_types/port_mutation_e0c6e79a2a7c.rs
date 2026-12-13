#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_GraphqlMutation {
    identity: std::rc::Rc<()>,
    f_query: crate::wire::WireText,
    f_field: crate::wire::WireText,
    f_variables: super::ReadonlyDictionary<super::Unknown>,
}
#[derive(Clone)] pub struct T_GraphqlMutation(std::rc::Rc<std::cell::RefCell<D_GraphqlMutation>>);
impl T_GraphqlMutation {
    pub fn new(f_query: crate::wire::WireText, f_field: crate::wire::WireText, f_variables: super::ReadonlyDictionary<super::Unknown>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_GraphqlMutation{identity: std::rc::Rc::new(()), f_query, f_field, f_variables})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_query(&self)->crate::wire::WireText{self.0.borrow().f_query.clone()}
    pub fn f_field(&self)->crate::wire::WireText{self.0.borrow().f_field.clone()}
    pub fn f_variables(&self)->super::ReadonlyDictionary<super::Unknown>{self.0.borrow().f_variables.clone()}
}

struct B_N_MutationResult_1 {
    identity: std::rc::Rc<()>,
    f_ok: crate::wire::LiteralBool<true>,
    f_payload: super::Unknown,
}
#[derive(Clone)] pub struct N_MutationResult_1(std::rc::Rc<std::cell::RefCell<B_N_MutationResult_1>>);
impl N_MutationResult_1 {
    pub fn new(f_ok: crate::wire::LiteralBool<true>, f_payload: super::Unknown)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_MutationResult_1{identity: std::rc::Rc::new(()), f_ok, f_payload})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_ok(&self)->crate::wire::LiteralBool<true>{self.0.borrow().f_ok.clone()}
    pub fn f_payload(&self)->super::Unknown{self.0.borrow().f_payload.clone()}
}

struct B_N_MutationResult_2 {
    identity: std::rc::Rc<()>,
    f_ok: crate::wire::LiteralBool<false>,
    f_code: crate::public_types::S_7ff0702c471b8b971d2c331e41e8e46deaab325c7887e34a9c30f7ceba55987f,
    f_message: crate::wire::WireText,
}
#[derive(Clone)] pub struct N_MutationResult_2(std::rc::Rc<std::cell::RefCell<B_N_MutationResult_2>>);
impl N_MutationResult_2 {
    pub fn new(f_ok: crate::wire::LiteralBool<false>, f_code: crate::public_types::S_7ff0702c471b8b971d2c331e41e8e46deaab325c7887e34a9c30f7ceba55987f, f_message: crate::wire::WireText)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_MutationResult_2{identity: std::rc::Rc::new(()), f_ok, f_code, f_message})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_ok(&self)->crate::wire::LiteralBool<false>{self.0.borrow().f_ok.clone()}
    pub fn f_code(&self)->crate::public_types::S_7ff0702c471b8b971d2c331e41e8e46deaab325c7887e34a9c30f7ceba55987f{self.0.borrow().f_code.clone()}
    pub fn f_message(&self)->crate::wire::WireText{self.0.borrow().f_message.clone()}
}
pub struct Z_N_MutationResult_2 {
    f_ok: crate::wire::LiteralBool<false>,
    f_code: crate::public_types::S_7ff0702c471b8b971d2c331e41e8e46deaab325c7887e34a9c30f7ceba55987f,
    f_message: crate::wire::WireText,
}
impl Z_N_MutationResult_2 {
    pub fn new(f_ok: crate::wire::LiteralBool<false>, f_code: crate::public_types::S_7ff0702c471b8b971d2c331e41e8e46deaab325c7887e34a9c30f7ceba55987f, f_message: crate::wire::WireText)->Self{Self{f_ok, f_code, f_message}}
    pub fn f_ok(&self)->&crate::wire::LiteralBool<false>{&self.f_ok}
    pub fn f_code(&self)->&crate::public_types::S_7ff0702c471b8b971d2c331e41e8e46deaab325c7887e34a9c30f7ceba55987f{&self.f_code}
    pub fn f_message(&self)->&crate::wire::WireText{&self.f_message}
}

#[derive(Clone)] pub enum U_MutationResult_0 { V0(crate::public_types::port_mutation_e0c6e79a2a7c::N_MutationResult_1), V1(crate::public_types::port_mutation_e0c6e79a2a7c::N_MutationResult_2) }

pub type T_MutationResult = crate::public_types::port_mutation_e0c6e79a2a7c::U_MutationResult_0;


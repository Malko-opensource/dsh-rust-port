#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct B_N_IndexParseResult_1 {
    identity: std::rc::Rc<()>,
    f_ok: crate::wire::LiteralBool<true>,
    f_index: crate::public_types::port_types_204fb3930965::T_MarketIndex,
}
#[derive(Clone)] pub struct N_IndexParseResult_1(std::rc::Rc<std::cell::RefCell<B_N_IndexParseResult_1>>);
impl N_IndexParseResult_1 {
    pub fn new(f_ok: crate::wire::LiteralBool<true>, f_index: crate::public_types::port_types_204fb3930965::T_MarketIndex)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_IndexParseResult_1{identity: std::rc::Rc::new(()), f_ok, f_index})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_ok(&self)->crate::wire::LiteralBool<true>{self.0.borrow().f_ok.clone()}
    pub fn f_index(&self)->crate::public_types::port_types_204fb3930965::T_MarketIndex{self.0.borrow().f_index.clone()}
}

struct B_N_IndexParseResult_2 {
    identity: std::rc::Rc<()>,
    f_ok: crate::wire::LiteralBool<false>,
    f_path: crate::wire::WireText,
    f_reason: crate::wire::WireText,
    f_message: crate::wire::WireText,
}
#[derive(Clone)] pub struct N_IndexParseResult_2(std::rc::Rc<std::cell::RefCell<B_N_IndexParseResult_2>>);
impl N_IndexParseResult_2 {
    pub fn new(f_ok: crate::wire::LiteralBool<false>, f_path: crate::wire::WireText, f_reason: crate::wire::WireText, f_message: crate::wire::WireText)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_IndexParseResult_2{identity: std::rc::Rc::new(()), f_ok, f_path, f_reason, f_message})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_ok(&self)->crate::wire::LiteralBool<false>{self.0.borrow().f_ok.clone()}
    pub fn f_path(&self)->crate::wire::WireText{self.0.borrow().f_path.clone()}
    pub fn f_reason(&self)->crate::wire::WireText{self.0.borrow().f_reason.clone()}
    pub fn f_message(&self)->crate::wire::WireText{self.0.borrow().f_message.clone()}
}
pub struct Z_N_IndexParseResult_2 {
    f_ok: crate::wire::LiteralBool<false>,
    f_path: crate::wire::WireText,
    f_reason: crate::wire::WireText,
    f_message: crate::wire::WireText,
}
impl Z_N_IndexParseResult_2 {
    pub fn new(f_ok: crate::wire::LiteralBool<false>, f_path: crate::wire::WireText, f_reason: crate::wire::WireText, f_message: crate::wire::WireText)->Self{Self{f_ok, f_path, f_reason, f_message}}
    pub fn f_ok(&self)->&crate::wire::LiteralBool<false>{&self.f_ok}
    pub fn f_path(&self)->&crate::wire::WireText{&self.f_path}
    pub fn f_reason(&self)->&crate::wire::WireText{&self.f_reason}
    pub fn f_message(&self)->&crate::wire::WireText{&self.f_message}
}

#[derive(Clone)] pub enum U_IndexParseResult_0 { V0(crate::public_types::port_parse_1854d480308e::N_IndexParseResult_1), V1(crate::public_types::port_parse_1854d480308e::N_IndexParseResult_2) }

pub type T_IndexParseResult = crate::public_types::port_parse_1854d480308e::U_IndexParseResult_0;


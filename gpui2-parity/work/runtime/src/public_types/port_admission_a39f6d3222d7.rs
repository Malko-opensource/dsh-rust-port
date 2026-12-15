#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct B_N_RenderedSection_1 {
    base: crate::public_types::port_projection_fdc678cb000f::T_CommittedSection,
    f_kind: crate::public_types::S_322c9404adda621c7a9c452f41a1e56b975f86169c1f276d8cf8f0e333ca0463,
    f_replacement: super::MaybeUndefined<crate::wire::WireText>,
    f_complete: bool,
}
#[derive(Clone)] pub struct N_RenderedSection_1(std::rc::Rc<std::cell::RefCell<B_N_RenderedSection_1>>);
impl N_RenderedSection_1 {
    pub fn new(f_name: crate::wire::WireText, f_order: f64, f_text: crate::wire::WireText, f_kind: crate::public_types::S_322c9404adda621c7a9c452f41a1e56b975f86169c1f276d8cf8f0e333ca0463, f_replacement: super::MaybeUndefined<crate::wire::WireText>, f_complete: bool)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_RenderedSection_1{base: <crate::public_types::port_projection_fdc678cb000f::T_CommittedSection>::new(f_name, f_order, f_text), f_kind, f_replacement, f_complete})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}
    pub fn as_base(&self)->crate::public_types::port_projection_fdc678cb000f::T_CommittedSection { self.0.borrow().base.clone() }
    pub fn object_identity(&self)->std::rc::Rc<()> { self.as_base().object_identity() }
    pub fn f_name(&self)->crate::wire::WireText{self.as_base().f_name()}
    pub fn f_order(&self)->f64{self.as_base().f_order()}
    pub fn f_text(&self)->crate::wire::WireText{self.as_base().f_text()}
    pub fn f_kind(&self)->crate::public_types::S_322c9404adda621c7a9c452f41a1e56b975f86169c1f276d8cf8f0e333ca0463{self.0.borrow().f_kind.clone()}
    pub fn f_replacement(&self)->super::MaybeUndefined<crate::wire::WireText>{self.0.borrow().f_replacement.clone()}
    pub fn f_complete(&self)->bool{self.0.borrow().f_complete.clone()}
}
pub struct Z_N_RenderedSection_1 {
    f_name: crate::wire::WireText,
    f_order: f64,
    f_text: crate::wire::WireText,
    f_kind: crate::public_types::S_322c9404adda621c7a9c452f41a1e56b975f86169c1f276d8cf8f0e333ca0463,
    f_replacement: super::MaybeUndefined<crate::wire::WireText>,
    f_complete: bool,
}
impl Z_N_RenderedSection_1 {
    pub fn new(f_name: crate::wire::WireText, f_order: f64, f_text: crate::wire::WireText, f_kind: crate::public_types::S_322c9404adda621c7a9c452f41a1e56b975f86169c1f276d8cf8f0e333ca0463, f_replacement: super::MaybeUndefined<crate::wire::WireText>, f_complete: bool)->Self{Self{f_name, f_order, f_text, f_kind, f_replacement, f_complete}}
    pub fn f_name(&self)->&crate::wire::WireText{&self.f_name}
    pub fn f_order(&self)->&f64{&self.f_order}
    pub fn f_text(&self)->&crate::wire::WireText{&self.f_text}
    pub fn f_kind(&self)->&crate::public_types::S_322c9404adda621c7a9c452f41a1e56b975f86169c1f276d8cf8f0e333ca0463{&self.f_kind}
    pub fn f_replacement(&self)->&super::MaybeUndefined<crate::wire::WireText>{&self.f_replacement}
    pub fn f_complete(&self)->&bool{&self.f_complete}
}

struct B_N_RenderedSection_2 {
    identity: std::rc::Rc<()>,
    f_kind: crate::public_types::S_96fd6b91e060722db7b861563318359835eb7facff58951d6e2b045bec4916ab,
    f_name: crate::wire::WireText,
    f_order: f64,
    f_notice: crate::wire::WireText,
    f_complete: bool,
}
#[derive(Clone)] pub struct N_RenderedSection_2(std::rc::Rc<std::cell::RefCell<B_N_RenderedSection_2>>);
impl N_RenderedSection_2 {
    pub fn new(f_kind: crate::public_types::S_96fd6b91e060722db7b861563318359835eb7facff58951d6e2b045bec4916ab, f_name: crate::wire::WireText, f_order: f64, f_notice: crate::wire::WireText, f_complete: bool)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_RenderedSection_2{identity: std::rc::Rc::new(()), f_kind, f_name, f_order, f_notice, f_complete})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_kind(&self)->crate::public_types::S_96fd6b91e060722db7b861563318359835eb7facff58951d6e2b045bec4916ab{self.0.borrow().f_kind.clone()}
    pub fn f_name(&self)->crate::wire::WireText{self.0.borrow().f_name.clone()}
    pub fn f_order(&self)->f64{self.0.borrow().f_order.clone()}
    pub fn f_notice(&self)->crate::wire::WireText{self.0.borrow().f_notice.clone()}
    pub fn f_complete(&self)->bool{self.0.borrow().f_complete.clone()}
}
pub struct Z_N_RenderedSection_2 {
    f_kind: crate::public_types::S_96fd6b91e060722db7b861563318359835eb7facff58951d6e2b045bec4916ab,
    f_name: crate::wire::WireText,
    f_order: f64,
    f_notice: crate::wire::WireText,
    f_complete: bool,
}
impl Z_N_RenderedSection_2 {
    pub fn new(f_kind: crate::public_types::S_96fd6b91e060722db7b861563318359835eb7facff58951d6e2b045bec4916ab, f_name: crate::wire::WireText, f_order: f64, f_notice: crate::wire::WireText, f_complete: bool)->Self{Self{f_kind, f_name, f_order, f_notice, f_complete}}
    pub fn f_kind(&self)->&crate::public_types::S_96fd6b91e060722db7b861563318359835eb7facff58951d6e2b045bec4916ab{&self.f_kind}
    pub fn f_name(&self)->&crate::wire::WireText{&self.f_name}
    pub fn f_order(&self)->&f64{&self.f_order}
    pub fn f_notice(&self)->&crate::wire::WireText{&self.f_notice}
    pub fn f_complete(&self)->&bool{&self.f_complete}
}

#[derive(Clone)] pub enum U_RenderedSection_0 { V0(crate::public_types::port_admission_a39f6d3222d7::N_RenderedSection_1), V1(crate::public_types::port_admission_a39f6d3222d7::N_RenderedSection_2) }

pub enum R_U_RenderedSection_0 { V0(super::Snapshot<crate::public_types::port_admission_a39f6d3222d7::Z_N_RenderedSection_1>), V1(super::Snapshot<crate::public_types::port_admission_a39f6d3222d7::Z_N_RenderedSection_2>) }

pub type T_RenderedSection = crate::public_types::port_admission_a39f6d3222d7::U_RenderedSection_0;


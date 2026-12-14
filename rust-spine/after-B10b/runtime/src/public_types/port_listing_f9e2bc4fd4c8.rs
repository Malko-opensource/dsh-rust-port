#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct B_N_ListedBadge_1 {
    identity: std::rc::Rc<()>,
    f_kind: crate::public_types::S_144a604d9d11d9b92208992014bd4971fefc0a79609ba84b2da763095c68166a,
    f_badge: crate::public_types::port_types_bc0471a62bde::T_LlmModelBadge,
}
#[derive(Clone)] pub struct N_ListedBadge_1(std::rc::Rc<std::cell::RefCell<B_N_ListedBadge_1>>);
impl N_ListedBadge_1 {
    pub fn new(f_kind: crate::public_types::S_144a604d9d11d9b92208992014bd4971fefc0a79609ba84b2da763095c68166a, f_badge: crate::public_types::port_types_bc0471a62bde::T_LlmModelBadge)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_ListedBadge_1{identity: std::rc::Rc::new(()), f_kind, f_badge})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_kind(&self)->crate::public_types::S_144a604d9d11d9b92208992014bd4971fefc0a79609ba84b2da763095c68166a{self.0.borrow().f_kind.clone()}
    pub fn f_badge(&self)->crate::public_types::port_types_bc0471a62bde::T_LlmModelBadge{self.0.borrow().f_badge.clone()}
}

struct B_N_ListedBadge_2 {
    identity: std::rc::Rc<()>,
    f_kind: crate::public_types::S_daab63b34064b8127359da0cad4fc68af781f433304d9e2e9c6d9b539882e17a,
    f_reason: crate::wire::WireText,
}
#[derive(Clone)] pub struct N_ListedBadge_2(std::rc::Rc<std::cell::RefCell<B_N_ListedBadge_2>>);
impl N_ListedBadge_2 {
    pub fn new(f_kind: crate::public_types::S_daab63b34064b8127359da0cad4fc68af781f433304d9e2e9c6d9b539882e17a, f_reason: crate::wire::WireText)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_ListedBadge_2{identity: std::rc::Rc::new(()), f_kind, f_reason})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_kind(&self)->crate::public_types::S_daab63b34064b8127359da0cad4fc68af781f433304d9e2e9c6d9b539882e17a{self.0.borrow().f_kind.clone()}
    pub fn f_reason(&self)->crate::wire::WireText{self.0.borrow().f_reason.clone()}
}
pub struct Z_N_ListedBadge_2 {
    f_kind: crate::public_types::S_daab63b34064b8127359da0cad4fc68af781f433304d9e2e9c6d9b539882e17a,
    f_reason: crate::wire::WireText,
}
impl Z_N_ListedBadge_2 {
    pub fn new(f_kind: crate::public_types::S_daab63b34064b8127359da0cad4fc68af781f433304d9e2e9c6d9b539882e17a, f_reason: crate::wire::WireText)->Self{Self{f_kind, f_reason}}
    pub fn f_kind(&self)->&crate::public_types::S_daab63b34064b8127359da0cad4fc68af781f433304d9e2e9c6d9b539882e17a{&self.f_kind}
    pub fn f_reason(&self)->&crate::wire::WireText{&self.f_reason}
}

#[derive(Clone)] pub enum U_ListedBadge_0 { V0(crate::public_types::port_listing_f9e2bc4fd4c8::N_ListedBadge_1), V1(crate::public_types::port_listing_f9e2bc4fd4c8::N_ListedBadge_2) }

pub type T_ListedBadge = crate::public_types::port_listing_f9e2bc4fd4c8::U_ListedBadge_0;


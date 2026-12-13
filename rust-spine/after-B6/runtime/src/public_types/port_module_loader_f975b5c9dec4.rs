#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct B_N_Resolution_1 {
    identity: std::rc::Rc<()>,
    f_kind: crate::public_types::S_7869283c0d14273f720716309207a8f0c24606d03c679d6b68e656ed8d86241d,
    f_specifier: crate::wire::WireText,
    f_factory: crate::public_types::port_module_loader_f975b5c9dec4::T_StaticModuleFactory,
}
#[derive(Clone)] pub struct N_Resolution_1(std::rc::Rc<std::cell::RefCell<B_N_Resolution_1>>);
impl N_Resolution_1 {
    pub fn new(f_kind: crate::public_types::S_7869283c0d14273f720716309207a8f0c24606d03c679d6b68e656ed8d86241d, f_specifier: crate::wire::WireText, f_factory: crate::public_types::port_module_loader_f975b5c9dec4::T_StaticModuleFactory)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_Resolution_1{identity: std::rc::Rc::new(()), f_kind, f_specifier, f_factory})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_kind(&self)->crate::public_types::S_7869283c0d14273f720716309207a8f0c24606d03c679d6b68e656ed8d86241d{self.0.borrow().f_kind.clone()}
    pub fn f_specifier(&self)->crate::wire::WireText{self.0.borrow().f_specifier.clone()}
    pub fn f_factory(&self)->crate::public_types::port_module_loader_f975b5c9dec4::T_StaticModuleFactory{self.0.borrow().f_factory.clone()}
}

struct B_N_Resolution_2 {
    identity: std::rc::Rc<()>,
    f_kind: crate::public_types::S_66a844ce6e5f9b5c99604c8d1a8ddebf2b7b2c55f1e50f91207bd118b51d7db2,
    f_path: crate::wire::WireText,
}
#[derive(Clone)] pub struct N_Resolution_2(std::rc::Rc<std::cell::RefCell<B_N_Resolution_2>>);
impl N_Resolution_2 {
    pub fn new(f_kind: crate::public_types::S_66a844ce6e5f9b5c99604c8d1a8ddebf2b7b2c55f1e50f91207bd118b51d7db2, f_path: crate::wire::WireText)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_Resolution_2{identity: std::rc::Rc::new(()), f_kind, f_path})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_kind(&self)->crate::public_types::S_66a844ce6e5f9b5c99604c8d1a8ddebf2b7b2c55f1e50f91207bd118b51d7db2{self.0.borrow().f_kind.clone()}
    pub fn f_path(&self)->crate::wire::WireText{self.0.borrow().f_path.clone()}
}
pub struct Z_N_Resolution_2 {
    f_kind: crate::public_types::S_66a844ce6e5f9b5c99604c8d1a8ddebf2b7b2c55f1e50f91207bd118b51d7db2,
    f_path: crate::wire::WireText,
}
impl Z_N_Resolution_2 {
    pub fn new(f_kind: crate::public_types::S_66a844ce6e5f9b5c99604c8d1a8ddebf2b7b2c55f1e50f91207bd118b51d7db2, f_path: crate::wire::WireText)->Self{Self{f_kind, f_path}}
    pub fn f_kind(&self)->&crate::public_types::S_66a844ce6e5f9b5c99604c8d1a8ddebf2b7b2c55f1e50f91207bd118b51d7db2{&self.f_kind}
    pub fn f_path(&self)->&crate::wire::WireText{&self.f_path}
}

#[derive(Clone)] pub enum U_Resolution_0 { V0(crate::public_types::port_module_loader_f975b5c9dec4::N_Resolution_1), V1(crate::public_types::port_module_loader_f975b5c9dec4::N_Resolution_2) }

pub type T_Resolution = crate::public_types::port_module_loader_f975b5c9dec4::U_Resolution_0;

pub type T_StaticModuleFactory = super::NativeCallable<super::Unknown, (), Vec<super::Unknown>, super::Unknown>;


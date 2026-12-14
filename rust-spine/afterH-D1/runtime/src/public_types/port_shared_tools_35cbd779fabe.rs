#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_SharedToolPaths {
    identity: std::rc::Rc<()>,
    f_paths: super::MaybeUndefined<super::ReadonlyArray<crate::wire::WireText>>,
    f_noFileEffect: bool,
}
#[derive(Clone)] pub struct T_SharedToolPaths(std::rc::Rc<std::cell::RefCell<D_SharedToolPaths>>);
impl T_SharedToolPaths {
    pub fn new(f_paths: super::MaybeUndefined<super::ReadonlyArray<crate::wire::WireText>>, f_noFileEffect: bool)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_SharedToolPaths{identity: std::rc::Rc::new(()), f_paths, f_noFileEffect})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_paths(&self)->super::MaybeUndefined<super::ReadonlyArray<crate::wire::WireText>>{self.0.borrow().f_paths.clone()}
    pub fn f_noFileEffect(&self)->bool{self.0.borrow().f_noFileEffect.clone()}
}
pub struct F_SharedToolPaths {
    f_paths: super::MaybeUndefined<super::FrozenArray<crate::wire::WireText>>,
    f_noFileEffect: bool,
}
impl F_SharedToolPaths {
    pub fn new(f_paths: super::MaybeUndefined<super::FrozenArray<crate::wire::WireText>>, f_noFileEffect: bool)->Self{Self{f_paths, f_noFileEffect}}
    pub fn f_paths(&self)->&super::MaybeUndefined<super::FrozenArray<crate::wire::WireText>>{&self.f_paths}
    pub fn f_noFileEffect(&self)->&bool{&self.f_noFileEffect}
}


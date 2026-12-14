#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_SessionLocation {
    identity: std::rc::Rc<()>,
    f_kind: crate::wire::WireText,
    f_path: crate::wire::WireText,
}
#[derive(Clone)] pub struct T_SessionLocation(std::rc::Rc<std::cell::RefCell<D_SessionLocation>>);
impl T_SessionLocation {
    pub fn new(f_kind: crate::wire::WireText, f_path: crate::wire::WireText)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_SessionLocation{identity: std::rc::Rc::new(()), f_kind, f_path})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_kind(&self)->crate::wire::WireText{self.0.borrow().f_kind.clone()}
    pub fn f_path(&self)->crate::wire::WireText{self.0.borrow().f_path.clone()}
}
pub struct F_SessionLocation {
    f_kind: crate::wire::WireText,
    f_path: crate::wire::WireText,
}
impl F_SessionLocation {
    pub fn new(f_kind: crate::wire::WireText, f_path: crate::wire::WireText)->Self{Self{f_kind, f_path}}
    pub fn f_kind(&self)->&crate::wire::WireText{&self.f_kind}
    pub fn f_path(&self)->&crate::wire::WireText{&self.f_path}
}


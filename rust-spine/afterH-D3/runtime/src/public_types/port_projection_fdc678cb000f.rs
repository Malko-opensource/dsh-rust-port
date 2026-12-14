#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_CommittedSection {
    identity: std::rc::Rc<()>,
    f_name: crate::wire::WireText,
    f_order: f64,
    f_text: crate::wire::WireText,
}
#[derive(Clone)] pub struct T_CommittedSection(std::rc::Rc<std::cell::RefCell<D_CommittedSection>>);
impl T_CommittedSection {
    pub fn new(f_name: crate::wire::WireText, f_order: f64, f_text: crate::wire::WireText)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_CommittedSection{identity: std::rc::Rc::new(()), f_name, f_order, f_text})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_name(&self)->crate::wire::WireText{self.0.borrow().f_name.clone()}
    pub fn f_order(&self)->f64{self.0.borrow().f_order.clone()}
    pub fn f_text(&self)->crate::wire::WireText{self.0.borrow().f_text.clone()}
}
pub struct F_CommittedSection {
    f_name: crate::wire::WireText,
    f_order: f64,
    f_text: crate::wire::WireText,
}
impl F_CommittedSection {
    pub fn new(f_name: crate::wire::WireText, f_order: f64, f_text: crate::wire::WireText)->Self{Self{f_name, f_order, f_text}}
    pub fn f_name(&self)->&crate::wire::WireText{&self.f_name}
    pub fn f_order(&self)->&f64{&self.f_order}
    pub fn f_text(&self)->&crate::wire::WireText{&self.f_text}
}


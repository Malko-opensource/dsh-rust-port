#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_TodoItem {
    identity: std::rc::Rc<()>,
    f_content: crate::wire::WireText,
    f_status: crate::public_types::S_2302daa5f27cb059fe6e9630c61e797ce92eaa51707b82f1b85811f7da881052,
}
#[derive(Clone)] pub struct T_TodoItem(std::rc::Rc<std::cell::RefCell<D_TodoItem>>);
impl T_TodoItem {
    pub fn new(f_content: crate::wire::WireText, f_status: crate::public_types::S_2302daa5f27cb059fe6e9630c61e797ce92eaa51707b82f1b85811f7da881052)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_TodoItem{identity: std::rc::Rc::new(()), f_content, f_status})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_content(&self)->crate::wire::WireText{self.0.borrow().f_content.clone()}
    pub fn set_f_content(&self,value:crate::wire::WireText){self.0.borrow_mut().f_content=value;}
    pub fn f_status(&self)->crate::public_types::S_2302daa5f27cb059fe6e9630c61e797ce92eaa51707b82f1b85811f7da881052{self.0.borrow().f_status.clone()}
    pub fn set_f_status(&self,value:crate::public_types::S_2302daa5f27cb059fe6e9630c61e797ce92eaa51707b82f1b85811f7da881052){self.0.borrow_mut().f_status=value;}
}
pub struct F_TodoItem {
    f_content: crate::wire::WireText,
    f_status: crate::public_types::S_2302daa5f27cb059fe6e9630c61e797ce92eaa51707b82f1b85811f7da881052,
}
impl F_TodoItem {
    pub fn new(f_content: crate::wire::WireText, f_status: crate::public_types::S_2302daa5f27cb059fe6e9630c61e797ce92eaa51707b82f1b85811f7da881052)->Self{Self{f_content, f_status}}
    pub fn f_content(&self)->&crate::wire::WireText{&self.f_content}
    pub fn f_status(&self)->&crate::public_types::S_2302daa5f27cb059fe6e9630c61e797ce92eaa51707b82f1b85811f7da881052{&self.f_status}
}


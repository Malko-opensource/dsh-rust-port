#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_LogMessage {
    identity: std::rc::Rc<()>,
    f_name: crate::wire::WireText,
    f_type: crate::public_types::S_58dd63f9c3254dcbe99b3ea088a5d404b203ca9c72274deab8e09efb5dbd83f1,
    f_args: super::ReadonlyArray<super::Unknown>,
}
#[derive(Clone)] pub struct T_LogMessage(std::rc::Rc<std::cell::RefCell<D_LogMessage>>);
impl T_LogMessage {
    pub fn new(f_name: crate::wire::WireText, f_type: crate::public_types::S_58dd63f9c3254dcbe99b3ea088a5d404b203ca9c72274deab8e09efb5dbd83f1, f_args: super::ReadonlyArray<super::Unknown>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_LogMessage{identity: std::rc::Rc::new(()), f_name, f_type, f_args})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_name(&self)->crate::wire::WireText{self.0.borrow().f_name.clone()}
    pub fn f_type(&self)->crate::public_types::S_58dd63f9c3254dcbe99b3ea088a5d404b203ca9c72274deab8e09efb5dbd83f1{self.0.borrow().f_type.clone()}
    pub fn f_args(&self)->super::ReadonlyArray<super::Unknown>{self.0.borrow().f_args.clone()}
}


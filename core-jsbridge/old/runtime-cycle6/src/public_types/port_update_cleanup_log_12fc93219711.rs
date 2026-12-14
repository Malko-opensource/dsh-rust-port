#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_UpdateCleanupFailure {
    identity: std::rc::Rc<()>,
    f_operation: crate::public_types::S_f03bd6c6963058577c8d65edfdd3be3e5396fbfa162e9bd1bc82cc55181a5d6e,
    f_path: crate::wire::WireText,
    f_error: super::Unknown,
}
#[derive(Clone)] pub struct T_UpdateCleanupFailure(std::rc::Rc<std::cell::RefCell<D_UpdateCleanupFailure>>);
impl T_UpdateCleanupFailure {
    pub fn new(f_operation: crate::public_types::S_f03bd6c6963058577c8d65edfdd3be3e5396fbfa162e9bd1bc82cc55181a5d6e, f_path: crate::wire::WireText, f_error: super::Unknown)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_UpdateCleanupFailure{identity: std::rc::Rc::new(()), f_operation, f_path, f_error})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_operation(&self)->crate::public_types::S_f03bd6c6963058577c8d65edfdd3be3e5396fbfa162e9bd1bc82cc55181a5d6e{self.0.borrow().f_operation.clone()}
    pub fn f_path(&self)->crate::wire::WireText{self.0.borrow().f_path.clone()}
    pub fn f_error(&self)->super::Unknown{self.0.borrow().f_error.clone()}
}


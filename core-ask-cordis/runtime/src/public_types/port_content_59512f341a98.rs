#![allow(non_snake_case,non_camel_case_types,dead_code)]

pub type T_ImageAttachmentAccessResolver = super::NativeCallable<super::Unknown, (crate::public_types::port_types_ab8501ad3776::T_ImageAttachmentRef,), Vec<super::Unknown>, super::MaybeUndefined<crate::public_types::port_content_59512f341a98::T_ImageAttachmentAccess>>;

struct D_ImageAttachmentAccess {
    identity: std::rc::Rc<()>,
    f_readonlyPath: crate::wire::WireText,
}
#[derive(Clone)] pub struct T_ImageAttachmentAccess(std::rc::Rc<std::cell::RefCell<D_ImageAttachmentAccess>>);
impl T_ImageAttachmentAccess {
    pub fn new(f_readonlyPath: crate::wire::WireText)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_ImageAttachmentAccess{identity: std::rc::Rc::new(()), f_readonlyPath})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_readonlyPath(&self)->crate::wire::WireText{self.0.borrow().f_readonlyPath.clone()}
    pub fn set_f_readonlyPath(&self,value:crate::wire::WireText){self.0.borrow_mut().f_readonlyPath=value;}
}
pub struct F_ImageAttachmentAccess {
    f_readonlyPath: crate::wire::WireText,
}
impl F_ImageAttachmentAccess {
    pub fn new(f_readonlyPath: crate::wire::WireText)->Self{Self{f_readonlyPath}}
    pub fn f_readonlyPath(&self)->&crate::wire::WireText{&self.f_readonlyPath}
}


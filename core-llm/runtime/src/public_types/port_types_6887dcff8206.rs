#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_FileUploadValue {
    identity: std::rc::Rc<()>,
    f_receiptId: crate::public_types::port_types_6887dcff8206::T_FileUploadReceiptId,
    f_file: crate::public_types::port_types_ab8501ad3776::T_FileAttachmentRef,
}
#[derive(Clone)] pub struct T_FileUploadValue(std::rc::Rc<std::cell::RefCell<D_FileUploadValue>>);
impl T_FileUploadValue {
    pub fn new(f_receiptId: crate::public_types::port_types_6887dcff8206::T_FileUploadReceiptId, f_file: crate::public_types::port_types_ab8501ad3776::T_FileAttachmentRef)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_FileUploadValue{identity: std::rc::Rc::new(()), f_receiptId, f_file})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_receiptId(&self)->crate::public_types::port_types_6887dcff8206::T_FileUploadReceiptId{self.0.borrow().f_receiptId.clone()}
    pub fn f_file(&self)->crate::public_types::port_types_ab8501ad3776::T_FileAttachmentRef{self.0.borrow().f_file.clone()}
}
pub struct F_FileUploadValue {
    f_receiptId: crate::public_types::port_types_6887dcff8206::T_FileUploadReceiptId,
    f_file: super::Snapshot<crate::public_types::port_types_ab8501ad3776::F_FileAttachmentRef>,
}
impl F_FileUploadValue {
    pub fn new(f_receiptId: crate::public_types::port_types_6887dcff8206::T_FileUploadReceiptId, f_file: super::Snapshot<crate::public_types::port_types_ab8501ad3776::F_FileAttachmentRef>)->Self{Self{f_receiptId, f_file}}
    pub fn f_receiptId(&self)->&crate::public_types::port_types_6887dcff8206::T_FileUploadReceiptId{&self.f_receiptId}
    pub fn f_file(&self)->&super::Snapshot<crate::public_types::port_types_ab8501ad3776::F_FileAttachmentRef>{&self.f_file}
}

pub type T_FileUploadReceiptId = crate::brand::BrandedString<super::B_e7cabb8dc91b285e107832a2cccc52300b2cf2ba2108b313e56d062cdd3a40c3>;

struct D_ImageUploadValue {
    identity: std::rc::Rc<()>,
    f_receiptId: crate::public_types::port_types_6887dcff8206::T_FileUploadReceiptId,
    f_image: crate::public_types::port_types_ab8501ad3776::T_ImageAttachmentRef,
}
#[derive(Clone)] pub struct T_ImageUploadValue(std::rc::Rc<std::cell::RefCell<D_ImageUploadValue>>);
impl T_ImageUploadValue {
    pub fn new(f_receiptId: crate::public_types::port_types_6887dcff8206::T_FileUploadReceiptId, f_image: crate::public_types::port_types_ab8501ad3776::T_ImageAttachmentRef)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_ImageUploadValue{identity: std::rc::Rc::new(()), f_receiptId, f_image})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_receiptId(&self)->crate::public_types::port_types_6887dcff8206::T_FileUploadReceiptId{self.0.borrow().f_receiptId.clone()}
    pub fn f_image(&self)->crate::public_types::port_types_ab8501ad3776::T_ImageAttachmentRef{self.0.borrow().f_image.clone()}
}
pub struct F_ImageUploadValue {
    f_receiptId: crate::public_types::port_types_6887dcff8206::T_FileUploadReceiptId,
    f_image: super::Snapshot<crate::public_types::port_types_ab8501ad3776::F_ImageAttachmentRef>,
}
impl F_ImageUploadValue {
    pub fn new(f_receiptId: crate::public_types::port_types_6887dcff8206::T_FileUploadReceiptId, f_image: super::Snapshot<crate::public_types::port_types_ab8501ad3776::F_ImageAttachmentRef>)->Self{Self{f_receiptId, f_image}}
    pub fn f_receiptId(&self)->&crate::public_types::port_types_6887dcff8206::T_FileUploadReceiptId{&self.f_receiptId}
    pub fn f_image(&self)->&super::Snapshot<crate::public_types::port_types_ab8501ad3776::F_ImageAttachmentRef>{&self.f_image}
}


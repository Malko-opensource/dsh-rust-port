#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_FileAttachmentRef {
    identity: std::rc::Rc<()>,
    f_attachmentId: crate::brands::port_brand_1514b74e0f86::T_AttachmentId,
    f_name: crate::wire::WireText,
    f_bytes: f64,
}
#[derive(Clone)] pub struct T_FileAttachmentRef(std::rc::Rc<std::cell::RefCell<D_FileAttachmentRef>>);
impl T_FileAttachmentRef {
    pub fn new(f_attachmentId: crate::brands::port_brand_1514b74e0f86::T_AttachmentId, f_name: crate::wire::WireText, f_bytes: f64)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_FileAttachmentRef{identity: std::rc::Rc::new(()), f_attachmentId, f_name, f_bytes})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_attachmentId(&self)->crate::brands::port_brand_1514b74e0f86::T_AttachmentId{self.0.borrow().f_attachmentId.clone()}
    pub fn set_f_attachmentId(&self,value:crate::brands::port_brand_1514b74e0f86::T_AttachmentId){self.0.borrow_mut().f_attachmentId=value;}
    pub fn f_name(&self)->crate::wire::WireText{self.0.borrow().f_name.clone()}
    pub fn set_f_name(&self,value:crate::wire::WireText){self.0.borrow_mut().f_name=value;}
    pub fn f_bytes(&self)->f64{self.0.borrow().f_bytes.clone()}
    pub fn set_f_bytes(&self,value:f64){self.0.borrow_mut().f_bytes=value;}
}
pub struct F_FileAttachmentRef {
    f_attachmentId: crate::brands::port_brand_1514b74e0f86::T_AttachmentId,
    f_name: crate::wire::WireText,
    f_bytes: f64,
}
impl F_FileAttachmentRef {
    pub fn new(f_attachmentId: crate::brands::port_brand_1514b74e0f86::T_AttachmentId, f_name: crate::wire::WireText, f_bytes: f64)->Self{Self{f_attachmentId, f_name, f_bytes}}
    pub fn f_attachmentId(&self)->&crate::brands::port_brand_1514b74e0f86::T_AttachmentId{&self.f_attachmentId}
    pub fn f_name(&self)->&crate::wire::WireText{&self.f_name}
    pub fn f_bytes(&self)->&f64{&self.f_bytes}
}

struct B_N_ImageAttachmentRef_0 {
    identity: std::rc::Rc<()>,
    f_width: f64,
    f_height: f64,
}
#[derive(Clone)] pub struct N_ImageAttachmentRef_0(std::rc::Rc<std::cell::RefCell<B_N_ImageAttachmentRef_0>>);
impl N_ImageAttachmentRef_0 {
    pub fn new(f_width: f64, f_height: f64)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_ImageAttachmentRef_0{identity: std::rc::Rc::new(()), f_width, f_height})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_width(&self)->f64{self.0.borrow().f_width.clone()}
    pub fn set_f_width(&self,value:f64){self.0.borrow_mut().f_width=value;}
    pub fn f_height(&self)->f64{self.0.borrow().f_height.clone()}
    pub fn set_f_height(&self,value:f64){self.0.borrow_mut().f_height=value;}
}
pub struct Z_N_ImageAttachmentRef_0 {
    f_width: f64,
    f_height: f64,
}
impl Z_N_ImageAttachmentRef_0 {
    pub fn new(f_width: f64, f_height: f64)->Self{Self{f_width, f_height}}
    pub fn f_width(&self)->&f64{&self.f_width}
    pub fn f_height(&self)->&f64{&self.f_height}
}

struct D_ImageAttachmentRef {
    identity: std::rc::Rc<()>,
    f_attachmentId: crate::brands::port_brand_1514b74e0f86::T_AttachmentId,
    f_mediaType: crate::contracts::port_types_ab8501ad3776::T_ImageMediaType,
    f_bytes: f64,
    f_width: f64,
    f_height: f64,
    f_name: super::MaybeMissing<crate::wire::WireText>,
    f_originalDimensions: super::MaybeMissing<crate::public_types::port_types_ab8501ad3776::N_ImageAttachmentRef_0>,
}
#[derive(Clone)] pub struct T_ImageAttachmentRef(std::rc::Rc<std::cell::RefCell<D_ImageAttachmentRef>>);
impl T_ImageAttachmentRef {
    pub fn new(f_attachmentId: crate::brands::port_brand_1514b74e0f86::T_AttachmentId, f_mediaType: crate::contracts::port_types_ab8501ad3776::T_ImageMediaType, f_bytes: f64, f_width: f64, f_height: f64, f_name: super::MaybeMissing<crate::wire::WireText>, f_originalDimensions: super::MaybeMissing<crate::public_types::port_types_ab8501ad3776::N_ImageAttachmentRef_0>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_ImageAttachmentRef{identity: std::rc::Rc::new(()), f_attachmentId, f_mediaType, f_bytes, f_width, f_height, f_name, f_originalDimensions})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_attachmentId(&self)->crate::brands::port_brand_1514b74e0f86::T_AttachmentId{self.0.borrow().f_attachmentId.clone()}
    pub fn set_f_attachmentId(&self,value:crate::brands::port_brand_1514b74e0f86::T_AttachmentId){self.0.borrow_mut().f_attachmentId=value;}
    pub fn f_mediaType(&self)->crate::contracts::port_types_ab8501ad3776::T_ImageMediaType{self.0.borrow().f_mediaType.clone()}
    pub fn set_f_mediaType(&self,value:crate::contracts::port_types_ab8501ad3776::T_ImageMediaType){self.0.borrow_mut().f_mediaType=value;}
    pub fn f_bytes(&self)->f64{self.0.borrow().f_bytes.clone()}
    pub fn set_f_bytes(&self,value:f64){self.0.borrow_mut().f_bytes=value;}
    pub fn f_width(&self)->f64{self.0.borrow().f_width.clone()}
    pub fn set_f_width(&self,value:f64){self.0.borrow_mut().f_width=value;}
    pub fn f_height(&self)->f64{self.0.borrow().f_height.clone()}
    pub fn set_f_height(&self,value:f64){self.0.borrow_mut().f_height=value;}
    pub fn f_name(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_name.clone()}
    pub fn set_f_name(&self,value:super::MaybeMissing<crate::wire::WireText>){self.0.borrow_mut().f_name=value;}
    pub fn f_originalDimensions(&self)->super::MaybeMissing<crate::public_types::port_types_ab8501ad3776::N_ImageAttachmentRef_0>{self.0.borrow().f_originalDimensions.clone()}
    pub fn set_f_originalDimensions(&self,value:super::MaybeMissing<crate::public_types::port_types_ab8501ad3776::N_ImageAttachmentRef_0>){self.0.borrow_mut().f_originalDimensions=value;}
}
pub struct F_ImageAttachmentRef {
    f_attachmentId: crate::brands::port_brand_1514b74e0f86::T_AttachmentId,
    f_mediaType: crate::contracts::port_types_ab8501ad3776::T_ImageMediaType,
    f_bytes: f64,
    f_width: f64,
    f_height: f64,
    f_name: super::MaybeMissing<crate::wire::WireText>,
    f_originalDimensions: super::MaybeMissing<super::Snapshot<crate::public_types::port_types_ab8501ad3776::Z_N_ImageAttachmentRef_0>>,
}
impl F_ImageAttachmentRef {
    pub fn new(f_attachmentId: crate::brands::port_brand_1514b74e0f86::T_AttachmentId, f_mediaType: crate::contracts::port_types_ab8501ad3776::T_ImageMediaType, f_bytes: f64, f_width: f64, f_height: f64, f_name: super::MaybeMissing<crate::wire::WireText>, f_originalDimensions: super::MaybeMissing<super::Snapshot<crate::public_types::port_types_ab8501ad3776::Z_N_ImageAttachmentRef_0>>)->Self{Self{f_attachmentId, f_mediaType, f_bytes, f_width, f_height, f_name, f_originalDimensions}}
    pub fn f_attachmentId(&self)->&crate::brands::port_brand_1514b74e0f86::T_AttachmentId{&self.f_attachmentId}
    pub fn f_mediaType(&self)->&crate::contracts::port_types_ab8501ad3776::T_ImageMediaType{&self.f_mediaType}
    pub fn f_bytes(&self)->&f64{&self.f_bytes}
    pub fn f_width(&self)->&f64{&self.f_width}
    pub fn f_height(&self)->&f64{&self.f_height}
    pub fn f_name(&self)->&super::MaybeMissing<crate::wire::WireText>{&self.f_name}
    pub fn f_originalDimensions(&self)->&super::MaybeMissing<super::Snapshot<crate::public_types::port_types_ab8501ad3776::Z_N_ImageAttachmentRef_0>>{&self.f_originalDimensions}
}

struct B_N_PromptContentPart_1 {
    identity: std::rc::Rc<()>,
    f_type: crate::public_types::S_3fe5850a7e2e9ae6b1f23c333f2ffbe21495fde945b6485d24fcf58169414f8b,
    f_text: crate::wire::WireText,
}
#[derive(Clone)] pub struct N_PromptContentPart_1(std::rc::Rc<std::cell::RefCell<B_N_PromptContentPart_1>>);
impl N_PromptContentPart_1 {
    pub fn new(f_type: crate::public_types::S_3fe5850a7e2e9ae6b1f23c333f2ffbe21495fde945b6485d24fcf58169414f8b, f_text: crate::wire::WireText)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_PromptContentPart_1{identity: std::rc::Rc::new(()), f_type, f_text})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_type(&self)->crate::public_types::S_3fe5850a7e2e9ae6b1f23c333f2ffbe21495fde945b6485d24fcf58169414f8b{self.0.borrow().f_type.clone()}
    pub fn f_text(&self)->crate::wire::WireText{self.0.borrow().f_text.clone()}
}
pub struct Z_N_PromptContentPart_1 {
    f_type: crate::public_types::S_3fe5850a7e2e9ae6b1f23c333f2ffbe21495fde945b6485d24fcf58169414f8b,
    f_text: crate::wire::WireText,
}
impl Z_N_PromptContentPart_1 {
    pub fn new(f_type: crate::public_types::S_3fe5850a7e2e9ae6b1f23c333f2ffbe21495fde945b6485d24fcf58169414f8b, f_text: crate::wire::WireText)->Self{Self{f_type, f_text}}
    pub fn f_type(&self)->&crate::public_types::S_3fe5850a7e2e9ae6b1f23c333f2ffbe21495fde945b6485d24fcf58169414f8b{&self.f_type}
    pub fn f_text(&self)->&crate::wire::WireText{&self.f_text}
}

struct B_N_PromptContentPart_2 {
    identity: std::rc::Rc<()>,
    f_type: crate::public_types::S_8e79b7dd85a286cfaddb27aa4478164bb57630a417092935ff4fcd84025de0b5,
    f_mediaType: crate::contracts::port_types_ab8501ad3776::T_ImageMediaType,
    f_data: crate::wire::WireText,
    f_name: super::MaybeMissing<crate::wire::WireText>,
}
#[derive(Clone)] pub struct N_PromptContentPart_2(std::rc::Rc<std::cell::RefCell<B_N_PromptContentPart_2>>);
impl N_PromptContentPart_2 {
    pub fn new(f_type: crate::public_types::S_8e79b7dd85a286cfaddb27aa4478164bb57630a417092935ff4fcd84025de0b5, f_mediaType: crate::contracts::port_types_ab8501ad3776::T_ImageMediaType, f_data: crate::wire::WireText, f_name: super::MaybeMissing<crate::wire::WireText>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_PromptContentPart_2{identity: std::rc::Rc::new(()), f_type, f_mediaType, f_data, f_name})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_type(&self)->crate::public_types::S_8e79b7dd85a286cfaddb27aa4478164bb57630a417092935ff4fcd84025de0b5{self.0.borrow().f_type.clone()}
    pub fn f_mediaType(&self)->crate::contracts::port_types_ab8501ad3776::T_ImageMediaType{self.0.borrow().f_mediaType.clone()}
    pub fn f_data(&self)->crate::wire::WireText{self.0.borrow().f_data.clone()}
    pub fn f_name(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_name.clone()}
}
pub struct Z_N_PromptContentPart_2 {
    f_type: crate::public_types::S_8e79b7dd85a286cfaddb27aa4478164bb57630a417092935ff4fcd84025de0b5,
    f_mediaType: crate::contracts::port_types_ab8501ad3776::T_ImageMediaType,
    f_data: crate::wire::WireText,
    f_name: super::MaybeMissing<crate::wire::WireText>,
}
impl Z_N_PromptContentPart_2 {
    pub fn new(f_type: crate::public_types::S_8e79b7dd85a286cfaddb27aa4478164bb57630a417092935ff4fcd84025de0b5, f_mediaType: crate::contracts::port_types_ab8501ad3776::T_ImageMediaType, f_data: crate::wire::WireText, f_name: super::MaybeMissing<crate::wire::WireText>)->Self{Self{f_type, f_mediaType, f_data, f_name}}
    pub fn f_type(&self)->&crate::public_types::S_8e79b7dd85a286cfaddb27aa4478164bb57630a417092935ff4fcd84025de0b5{&self.f_type}
    pub fn f_mediaType(&self)->&crate::contracts::port_types_ab8501ad3776::T_ImageMediaType{&self.f_mediaType}
    pub fn f_data(&self)->&crate::wire::WireText{&self.f_data}
    pub fn f_name(&self)->&super::MaybeMissing<crate::wire::WireText>{&self.f_name}
}

#[derive(Clone)] pub enum U_PromptContentPart_0 { V0(crate::public_types::port_types_ab8501ad3776::N_PromptContentPart_1), V1(crate::public_types::port_types_ab8501ad3776::N_PromptContentPart_2) }

pub enum R_U_PromptContentPart_0 { V0(super::Snapshot<crate::public_types::port_types_ab8501ad3776::Z_N_PromptContentPart_1>), V1(super::Snapshot<crate::public_types::port_types_ab8501ad3776::Z_N_PromptContentPart_2>) }

pub type T_PromptContentPart = crate::public_types::port_types_ab8501ad3776::U_PromptContentPart_0;


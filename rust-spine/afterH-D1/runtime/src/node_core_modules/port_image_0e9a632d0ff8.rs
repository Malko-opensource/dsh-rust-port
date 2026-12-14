#![allow(non_camel_case_types,non_snake_case)]
use std::rc::Rc;
#[derive(Clone)] pub struct C_PtcImage(Rc<()>);
pub struct Realm(C_PtcImage);
impl Default for Realm { fn default()->Self { Self(C_PtcImage(Rc::new(()))) } }
impl Realm { pub fn load(&self)->C_PtcImage { self.0.clone() } }
#[derive(Clone)] pub struct T_PtcImage(Rc<Fields>);
struct Fields { class: C_PtcImage,
    f_path: crate::wire::WireText,
    f_attachment: crate::public_types::port_types_ab8501ad3776::T_ImageAttachmentRef,
}
#[derive(Clone)] pub struct Readonly_attachment(crate::public_types::port_types_ab8501ad3776::T_ImageAttachmentRef);
impl Readonly_attachment {
    pub fn f_attachmentId(&self)->crate::brands::port_brand_1514b74e0f86::T_AttachmentId { self.0.f_attachmentId() }
    pub fn f_mediaType(&self)->crate::contracts::port_types_ab8501ad3776::T_ImageMediaType { self.0.f_mediaType() }
    pub fn f_bytes(&self)->f64 { self.0.f_bytes() }
    pub fn f_width(&self)->f64 { self.0.f_width() }
    pub fn f_height(&self)->f64 { self.0.f_height() }
    pub fn f_name(&self)->crate::public_types::MaybeMissing<crate::wire::WireText> { self.0.f_name() }
    pub fn f_originalDimensions(&self)->crate::public_types::MaybeMissing<crate::public_types::port_types_ab8501ad3776::N_ImageAttachmentRef_0> { self.0.f_originalDimensions() }
    pub fn same_object(&self,source:&crate::public_types::port_types_ab8501ad3776::T_ImageAttachmentRef)->bool { self.0.same_object(source) }
}
#[derive(Clone)] pub enum OwnProperty {
    P_path(crate::wire::WireText),
    P_attachment(Readonly_attachment),
}
impl C_PtcImage {
    pub fn same_constructor(&self,other:&Self)->bool { Rc::ptr_eq(&self.0,&other.0) }
    pub fn construct(&self,arg_path:crate::wire::WireText,arg_attachment:crate::public_types::port_types_ab8501ad3776::T_ImageAttachmentRef)->T_PtcImage {
        T_PtcImage(Rc::new(Fields {class:self.clone(),f_path:arg_path,f_attachment:arg_attachment}))
    }
    pub fn is_instance(&self,value:&dyn std::any::Any)->bool { value.downcast_ref::<T_PtcImage>().is_some_and(|v|self.same_constructor(&v.0.class)) }
}
impl T_PtcImage {
    pub fn same_object(&self,other:&Self)->bool { Rc::ptr_eq(&self.0,&other.0) }
    pub fn constructor(&self)->C_PtcImage { self.0.class.clone() }
    pub fn is_frozen(&self)->bool { true }
    pub fn own_descriptor(&self,key:&[u16])->Option<super::FrozenDescriptor<OwnProperty>> { self.get_own(key).map(super::FrozenDescriptor) }
    pub fn own_keys(&self)->&'static [&'static [u16]] { &[&[112,97,116,104],&[97,116,116,97,99,104,109,101,110,116]] }
    pub fn f_path(&self)->crate::wire::WireText { self.0.f_path.clone() }
    pub fn f_attachment(&self)->Readonly_attachment { Readonly_attachment(self.0.f_attachment.clone()) }
    pub fn get_own(&self,key:&[u16])->Option<OwnProperty> {
        if key==&[112,97,116,104] { return Some(OwnProperty::P_path(self.f_path())); }
        if key==&[97,116,116,97,99,104,109,101,110,116] { return Some(OwnProperty::P_attachment(self.f_attachment())); }
        None
    }
}
pub fn import_0_364(realm:&Realm)->C_PtcImage { realm.load() }

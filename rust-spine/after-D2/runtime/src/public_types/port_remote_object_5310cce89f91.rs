#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_RuntimeRemoteObject<P_0: super::StringValue> {
    identity: std::rc::Rc<()>,
    f_descriptor: crate::public_types::port_remote_object_5310cce89f91::T_RuntimeRemoteObjectDescriptor,
    f_object: super::MaybeMissing<crate::public_types::port_remote_object_5310cce89f91::T_RuntimeBackendObjectReference<P_0>>,
    f_semanticReference: super::MaybeMissing<crate::public_types::port_object_reference_49986165e9b6::T_InspectorObjectReference>,
}
#[derive(Clone)] pub struct T_RuntimeRemoteObject<P_0: super::StringValue>(std::rc::Rc<std::cell::RefCell<D_RuntimeRemoteObject<P_0>>>);
impl<P_0: super::StringValue> T_RuntimeRemoteObject<P_0> {
    pub fn new(f_descriptor: crate::public_types::port_remote_object_5310cce89f91::T_RuntimeRemoteObjectDescriptor, f_object: super::MaybeMissing<crate::public_types::port_remote_object_5310cce89f91::T_RuntimeBackendObjectReference<P_0>>, f_semanticReference: super::MaybeMissing<crate::public_types::port_object_reference_49986165e9b6::T_InspectorObjectReference>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_RuntimeRemoteObject{identity: std::rc::Rc::new(()), f_descriptor, f_object, f_semanticReference})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_descriptor(&self)->crate::public_types::port_remote_object_5310cce89f91::T_RuntimeRemoteObjectDescriptor{self.0.borrow().f_descriptor.clone()}
    pub fn f_object(&self)->super::MaybeMissing<crate::public_types::port_remote_object_5310cce89f91::T_RuntimeBackendObjectReference<P_0>>{self.0.borrow().f_object.clone()}
    pub fn f_semanticReference(&self)->super::MaybeMissing<crate::public_types::port_object_reference_49986165e9b6::T_InspectorObjectReference>{self.0.borrow().f_semanticReference.clone()}
}

struct D_RuntimeRemoteObjectDescriptor {
    identity: std::rc::Rc<()>,
    f_type: crate::contracts::port_remote_object_5310cce89f91::T_RuntimeRemoteObjectType,
    f_subtype: super::MaybeMissing<crate::contracts::port_remote_object_5310cce89f91::T_RuntimeRemoteObjectSubtype>,
    f_className: super::MaybeMissing<crate::wire::WireText>,
    f_value: super::MaybeMissing<crate::public_types::port_json_09a4a81a199a::T_InspectorJsonValue>,
    f_unserializableValue: super::MaybeMissing<crate::wire::WireText>,
    f_description: super::MaybeMissing<crate::wire::WireText>,
    f_preview: super::MaybeMissing<crate::public_types::port_remote_object_5310cce89f91::T_RuntimeObjectPreview>,
}
#[derive(Clone)] pub struct T_RuntimeRemoteObjectDescriptor(std::rc::Rc<std::cell::RefCell<D_RuntimeRemoteObjectDescriptor>>);
impl T_RuntimeRemoteObjectDescriptor {
    pub fn new(f_type: crate::contracts::port_remote_object_5310cce89f91::T_RuntimeRemoteObjectType, f_subtype: super::MaybeMissing<crate::contracts::port_remote_object_5310cce89f91::T_RuntimeRemoteObjectSubtype>, f_className: super::MaybeMissing<crate::wire::WireText>, f_value: super::MaybeMissing<crate::public_types::port_json_09a4a81a199a::T_InspectorJsonValue>, f_unserializableValue: super::MaybeMissing<crate::wire::WireText>, f_description: super::MaybeMissing<crate::wire::WireText>, f_preview: super::MaybeMissing<crate::public_types::port_remote_object_5310cce89f91::T_RuntimeObjectPreview>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_RuntimeRemoteObjectDescriptor{identity: std::rc::Rc::new(()), f_type, f_subtype, f_className, f_value, f_unserializableValue, f_description, f_preview})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_type(&self)->crate::contracts::port_remote_object_5310cce89f91::T_RuntimeRemoteObjectType{self.0.borrow().f_type.clone()}
    pub fn f_subtype(&self)->super::MaybeMissing<crate::contracts::port_remote_object_5310cce89f91::T_RuntimeRemoteObjectSubtype>{self.0.borrow().f_subtype.clone()}
    pub fn f_className(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_className.clone()}
    pub fn f_value(&self)->super::MaybeMissing<crate::public_types::port_json_09a4a81a199a::T_InspectorJsonValue>{self.0.borrow().f_value.clone()}
    pub fn f_unserializableValue(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_unserializableValue.clone()}
    pub fn f_description(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_description.clone()}
    pub fn f_preview(&self)->super::MaybeMissing<crate::public_types::port_remote_object_5310cce89f91::T_RuntimeObjectPreview>{self.0.borrow().f_preview.clone()}
}

struct D_RuntimeObjectPreview {
    identity: std::rc::Rc<()>,
    f_type: crate::contracts::port_remote_object_5310cce89f91::T_RuntimeRemoteObjectType,
    f_subtype: super::MaybeMissing<crate::contracts::port_remote_object_5310cce89f91::T_RuntimeRemoteObjectSubtype>,
    f_description: super::MaybeMissing<crate::wire::WireText>,
    f_overflow: bool,
    f_properties: super::ReadonlyArray<crate::public_types::port_remote_object_5310cce89f91::T_RuntimePropertyPreview>,
}
#[derive(Clone)] pub struct T_RuntimeObjectPreview(std::rc::Rc<std::cell::RefCell<D_RuntimeObjectPreview>>);
impl T_RuntimeObjectPreview {
    pub fn new(f_type: crate::contracts::port_remote_object_5310cce89f91::T_RuntimeRemoteObjectType, f_subtype: super::MaybeMissing<crate::contracts::port_remote_object_5310cce89f91::T_RuntimeRemoteObjectSubtype>, f_description: super::MaybeMissing<crate::wire::WireText>, f_overflow: bool, f_properties: super::ReadonlyArray<crate::public_types::port_remote_object_5310cce89f91::T_RuntimePropertyPreview>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_RuntimeObjectPreview{identity: std::rc::Rc::new(()), f_type, f_subtype, f_description, f_overflow, f_properties})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_type(&self)->crate::contracts::port_remote_object_5310cce89f91::T_RuntimeRemoteObjectType{self.0.borrow().f_type.clone()}
    pub fn f_subtype(&self)->super::MaybeMissing<crate::contracts::port_remote_object_5310cce89f91::T_RuntimeRemoteObjectSubtype>{self.0.borrow().f_subtype.clone()}
    pub fn f_description(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_description.clone()}
    pub fn f_overflow(&self)->bool{self.0.borrow().f_overflow.clone()}
    pub fn f_properties(&self)->super::ReadonlyArray<crate::public_types::port_remote_object_5310cce89f91::T_RuntimePropertyPreview>{self.0.borrow().f_properties.clone()}
}

struct D_RuntimePropertyPreview {
    identity: std::rc::Rc<()>,
    f_name: crate::wire::WireText,
    f_type: crate::public_types::S_2896d6d827f8713be7bfd57793c69a5276db86dce6571ddf7482457b43b03c97,
    f_value: super::MaybeMissing<crate::wire::WireText>,
    f_valuePreview: super::MaybeMissing<crate::public_types::port_remote_object_5310cce89f91::T_RuntimeObjectPreview>,
    f_subtype: super::MaybeMissing<crate::contracts::port_remote_object_5310cce89f91::T_RuntimeRemoteObjectSubtype>,
}
#[derive(Clone)] pub struct T_RuntimePropertyPreview(std::rc::Rc<std::cell::RefCell<D_RuntimePropertyPreview>>);
impl T_RuntimePropertyPreview {
    pub fn new(f_name: crate::wire::WireText, f_type: crate::public_types::S_2896d6d827f8713be7bfd57793c69a5276db86dce6571ddf7482457b43b03c97, f_value: super::MaybeMissing<crate::wire::WireText>, f_valuePreview: super::MaybeMissing<crate::public_types::port_remote_object_5310cce89f91::T_RuntimeObjectPreview>, f_subtype: super::MaybeMissing<crate::contracts::port_remote_object_5310cce89f91::T_RuntimeRemoteObjectSubtype>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_RuntimePropertyPreview{identity: std::rc::Rc::new(()), f_name, f_type, f_value, f_valuePreview, f_subtype})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_name(&self)->crate::wire::WireText{self.0.borrow().f_name.clone()}
    pub fn f_type(&self)->crate::public_types::S_2896d6d827f8713be7bfd57793c69a5276db86dce6571ddf7482457b43b03c97{self.0.borrow().f_type.clone()}
    pub fn f_value(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_value.clone()}
    pub fn f_valuePreview(&self)->super::MaybeMissing<crate::public_types::port_remote_object_5310cce89f91::T_RuntimeObjectPreview>{self.0.borrow().f_valuePreview.clone()}
    pub fn f_subtype(&self)->super::MaybeMissing<crate::contracts::port_remote_object_5310cce89f91::T_RuntimeRemoteObjectSubtype>{self.0.borrow().f_subtype.clone()}
}

struct D_RuntimeBackendObjectReference<P_0: super::StringValue> {
    identity: std::rc::Rc<()>,
    f_handle: P_0,
}
#[derive(Clone)] pub struct T_RuntimeBackendObjectReference<P_0: super::StringValue>(std::rc::Rc<std::cell::RefCell<D_RuntimeBackendObjectReference<P_0>>>);
impl<P_0: super::StringValue> T_RuntimeBackendObjectReference<P_0> {
    pub fn new(f_handle: P_0)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_RuntimeBackendObjectReference{identity: std::rc::Rc::new(()), f_handle})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_handle(&self)->P_0{self.0.borrow().f_handle.clone()}
}
pub struct F_RuntimeBackendObjectReference<P_0: super::StringValue> {
    f_handle: P_0,
}
impl<P_0: super::StringValue> F_RuntimeBackendObjectReference<P_0> {
    pub fn new(f_handle: P_0)->Self{Self{f_handle}}
    pub fn f_handle(&self)->&P_0{&self.f_handle}
}

pub type G_cededcd373eb06db633620552faa0e8152d0ed2b865728486264ef63c0fea9e7 = crate::public_types::port_remote_object_5310cce89f91::T_RuntimeRemoteObject<crate::public_types::port_ids_ad921bc4de48::T_ClientRemoteObjectHandle>;

pub use crate::contracts::port_remote_object_5310cce89f91::T_RuntimeRemoteObjectType as T_RuntimeRemoteObjectType;

pub use crate::contracts::port_remote_object_5310cce89f91::T_RuntimeRemoteObjectSubtype as T_RuntimeRemoteObjectSubtype;


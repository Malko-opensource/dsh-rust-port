#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_InspectorObjectReference {
    identity: std::rc::Rc<()>,
    f_registryId: crate::public_types::port_ids_35ce3215556e::T_InspectorObjectRegistryId,
    f_handle: crate::public_types::port_ids_35ce3215556e::T_InspectorObjectHandle,
}
#[derive(Clone)] pub struct T_InspectorObjectReference(std::rc::Rc<std::cell::RefCell<D_InspectorObjectReference>>);
impl T_InspectorObjectReference {
    pub fn new(f_registryId: crate::public_types::port_ids_35ce3215556e::T_InspectorObjectRegistryId, f_handle: crate::public_types::port_ids_35ce3215556e::T_InspectorObjectHandle)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_InspectorObjectReference{identity: std::rc::Rc::new(()), f_registryId, f_handle})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_registryId(&self)->crate::public_types::port_ids_35ce3215556e::T_InspectorObjectRegistryId{self.0.borrow().f_registryId.clone()}
    pub fn f_handle(&self)->crate::public_types::port_ids_35ce3215556e::T_InspectorObjectHandle{self.0.borrow().f_handle.clone()}
}
pub struct F_InspectorObjectReference {
    f_registryId: crate::public_types::port_ids_35ce3215556e::T_InspectorObjectRegistryId,
    f_handle: crate::public_types::port_ids_35ce3215556e::T_InspectorObjectHandle,
}
impl F_InspectorObjectReference {
    pub fn new(f_registryId: crate::public_types::port_ids_35ce3215556e::T_InspectorObjectRegistryId, f_handle: crate::public_types::port_ids_35ce3215556e::T_InspectorObjectHandle)->Self{Self{f_registryId, f_handle}}
    pub fn f_registryId(&self)->&crate::public_types::port_ids_35ce3215556e::T_InspectorObjectRegistryId{&self.f_registryId}
    pub fn f_handle(&self)->&crate::public_types::port_ids_35ce3215556e::T_InspectorObjectHandle{&self.f_handle}
}


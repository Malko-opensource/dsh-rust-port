#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_InspectorRealmDescriptor {
    identity: std::rc::Rc<()>,
    f_realmId: crate::public_types::port_ids_3b62ccdb4536::T_InspectorRealmId,
    f_sourceId: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceId,
    f_generation: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceGeneration,
    f_kind: crate::public_types::S_d59e52287d1da7adf6d27e43b98593065f3ac08242aba049ec1f7180c4daedfa,
    f_label: crate::wire::WireText,
}
#[derive(Clone)] pub struct T_InspectorRealmDescriptor(std::rc::Rc<std::cell::RefCell<D_InspectorRealmDescriptor>>);
impl T_InspectorRealmDescriptor {
    pub fn new(f_realmId: crate::public_types::port_ids_3b62ccdb4536::T_InspectorRealmId, f_sourceId: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceId, f_generation: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceGeneration, f_kind: crate::public_types::S_d59e52287d1da7adf6d27e43b98593065f3ac08242aba049ec1f7180c4daedfa, f_label: crate::wire::WireText)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_InspectorRealmDescriptor{identity: std::rc::Rc::new(()), f_realmId, f_sourceId, f_generation, f_kind, f_label})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_realmId(&self)->crate::public_types::port_ids_3b62ccdb4536::T_InspectorRealmId{self.0.borrow().f_realmId.clone()}
    pub fn f_sourceId(&self)->crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceId{self.0.borrow().f_sourceId.clone()}
    pub fn f_generation(&self)->crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceGeneration{self.0.borrow().f_generation.clone()}
    pub fn f_kind(&self)->crate::public_types::S_d59e52287d1da7adf6d27e43b98593065f3ac08242aba049ec1f7180c4daedfa{self.0.borrow().f_kind.clone()}
    pub fn f_label(&self)->crate::wire::WireText{self.0.borrow().f_label.clone()}
}
pub struct F_InspectorRealmDescriptor {
    f_realmId: crate::public_types::port_ids_3b62ccdb4536::T_InspectorRealmId,
    f_sourceId: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceId,
    f_generation: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceGeneration,
    f_kind: crate::public_types::S_d59e52287d1da7adf6d27e43b98593065f3ac08242aba049ec1f7180c4daedfa,
    f_label: crate::wire::WireText,
}
impl F_InspectorRealmDescriptor {
    pub fn new(f_realmId: crate::public_types::port_ids_3b62ccdb4536::T_InspectorRealmId, f_sourceId: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceId, f_generation: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceGeneration, f_kind: crate::public_types::S_d59e52287d1da7adf6d27e43b98593065f3ac08242aba049ec1f7180c4daedfa, f_label: crate::wire::WireText)->Self{Self{f_realmId, f_sourceId, f_generation, f_kind, f_label}}
    pub fn f_realmId(&self)->&crate::public_types::port_ids_3b62ccdb4536::T_InspectorRealmId{&self.f_realmId}
    pub fn f_sourceId(&self)->&crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceId{&self.f_sourceId}
    pub fn f_generation(&self)->&crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceGeneration{&self.f_generation}
    pub fn f_kind(&self)->&crate::public_types::S_d59e52287d1da7adf6d27e43b98593065f3ac08242aba049ec1f7180c4daedfa{&self.f_kind}
    pub fn f_label(&self)->&crate::wire::WireText{&self.f_label}
}


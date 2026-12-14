#![allow(non_snake_case,non_camel_case_types,dead_code)]

pub type T_RuntimeObjectObserver = super::NativeCallable<super::Unknown, (crate::public_types::port_ids_1a45daffca95::T_CdpRemoteObjectId, crate::public_types::port_realm_dfb27f01b54d::T_InspectorRealmDescriptor, crate::public_types::port_object_reference_49986165e9b6::T_InspectorObjectReference, super::MaybeUndefined<crate::wire::WireText>,), Vec<super::Unknown>, super::MaybeUndefined<crate::public_types::port_object_table_e43009307050::T_RuntimeObjectPresentation>>;

struct D_RuntimeObjectPresentation {
    identity: std::rc::Rc<()>,
    f_subtype: crate::public_types::S_76d4a23e369c37b9ded0bc76896b360ce2abbc87e24c4fe01766f3751b597774,
    f_className: crate::wire::WireText,
    f_description: crate::wire::WireText,
}
#[derive(Clone)] pub struct T_RuntimeObjectPresentation(std::rc::Rc<std::cell::RefCell<D_RuntimeObjectPresentation>>);
impl T_RuntimeObjectPresentation {
    pub fn new(f_subtype: crate::public_types::S_76d4a23e369c37b9ded0bc76896b360ce2abbc87e24c4fe01766f3751b597774, f_className: crate::wire::WireText, f_description: crate::wire::WireText)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_RuntimeObjectPresentation{identity: std::rc::Rc::new(()), f_subtype, f_className, f_description})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_subtype(&self)->crate::public_types::S_76d4a23e369c37b9ded0bc76896b360ce2abbc87e24c4fe01766f3751b597774{self.0.borrow().f_subtype.clone()}
    pub fn f_className(&self)->crate::wire::WireText{self.0.borrow().f_className.clone()}
    pub fn f_description(&self)->crate::wire::WireText{self.0.borrow().f_description.clone()}
}
pub struct F_RuntimeObjectPresentation {
    f_subtype: crate::public_types::S_76d4a23e369c37b9ded0bc76896b360ce2abbc87e24c4fe01766f3751b597774,
    f_className: crate::wire::WireText,
    f_description: crate::wire::WireText,
}
impl F_RuntimeObjectPresentation {
    pub fn new(f_subtype: crate::public_types::S_76d4a23e369c37b9ded0bc76896b360ce2abbc87e24c4fe01766f3751b597774, f_className: crate::wire::WireText, f_description: crate::wire::WireText)->Self{Self{f_subtype, f_className, f_description}}
    pub fn f_subtype(&self)->&crate::public_types::S_76d4a23e369c37b9ded0bc76896b360ce2abbc87e24c4fe01766f3751b597774{&self.f_subtype}
    pub fn f_className(&self)->&crate::wire::WireText{&self.f_className}
    pub fn f_description(&self)->&crate::wire::WireText{&self.f_description}
}

struct D_CdpRuntimeCompletion {
    identity: std::rc::Rc<()>,
    f_result: super::ReadonlyDictionary<super::Unknown>,
    f_exceptionDetails: super::MaybeMissing<super::ReadonlyDictionary<super::Unknown>>,
}
#[derive(Clone)] pub struct T_CdpRuntimeCompletion(std::rc::Rc<std::cell::RefCell<D_CdpRuntimeCompletion>>);
impl T_CdpRuntimeCompletion {
    pub fn new(f_result: super::ReadonlyDictionary<super::Unknown>, f_exceptionDetails: super::MaybeMissing<super::ReadonlyDictionary<super::Unknown>>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_CdpRuntimeCompletion{identity: std::rc::Rc::new(()), f_result, f_exceptionDetails})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_result(&self)->super::ReadonlyDictionary<super::Unknown>{self.0.borrow().f_result.clone()}
    pub fn f_exceptionDetails(&self)->super::MaybeMissing<super::ReadonlyDictionary<super::Unknown>>{self.0.borrow().f_exceptionDetails.clone()}
}

struct D_CdpGetPropertiesResult {
    identity: std::rc::Rc<()>,
    f_result: super::ReadonlyArray<super::ReadonlyDictionary<super::Unknown>>,
    f_internalProperties: super::MaybeMissing<super::ReadonlyArray<super::ReadonlyDictionary<super::Unknown>>>,
    f_privateProperties: super::MaybeMissing<super::ReadonlyArray<super::ReadonlyDictionary<super::Unknown>>>,
    f_exceptionDetails: super::MaybeMissing<super::ReadonlyDictionary<super::Unknown>>,
}
#[derive(Clone)] pub struct T_CdpGetPropertiesResult(std::rc::Rc<std::cell::RefCell<D_CdpGetPropertiesResult>>);
impl T_CdpGetPropertiesResult {
    pub fn new(f_result: super::ReadonlyArray<super::ReadonlyDictionary<super::Unknown>>, f_internalProperties: super::MaybeMissing<super::ReadonlyArray<super::ReadonlyDictionary<super::Unknown>>>, f_privateProperties: super::MaybeMissing<super::ReadonlyArray<super::ReadonlyDictionary<super::Unknown>>>, f_exceptionDetails: super::MaybeMissing<super::ReadonlyDictionary<super::Unknown>>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_CdpGetPropertiesResult{identity: std::rc::Rc::new(()), f_result, f_internalProperties, f_privateProperties, f_exceptionDetails})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_result(&self)->super::ReadonlyArray<super::ReadonlyDictionary<super::Unknown>>{self.0.borrow().f_result.clone()}
    pub fn f_internalProperties(&self)->super::MaybeMissing<super::ReadonlyArray<super::ReadonlyDictionary<super::Unknown>>>{self.0.borrow().f_internalProperties.clone()}
    pub fn f_privateProperties(&self)->super::MaybeMissing<super::ReadonlyArray<super::ReadonlyDictionary<super::Unknown>>>{self.0.borrow().f_privateProperties.clone()}
    pub fn f_exceptionDetails(&self)->super::MaybeMissing<super::ReadonlyDictionary<super::Unknown>>{self.0.borrow().f_exceptionDetails.clone()}
}

struct D_CdpRuntimeEvent {
    identity: std::rc::Rc<()>,
    f_method: crate::public_types::S_ba86900e0d27c44a415058cd1d94a93a4bf6909b14e1e868905a51513b53811d,
    f_params: super::ReadonlyDictionary<super::Unknown>,
}
#[derive(Clone)] pub struct T_CdpRuntimeEvent(std::rc::Rc<std::cell::RefCell<D_CdpRuntimeEvent>>);
impl T_CdpRuntimeEvent {
    pub fn new(f_method: crate::public_types::S_ba86900e0d27c44a415058cd1d94a93a4bf6909b14e1e868905a51513b53811d, f_params: super::ReadonlyDictionary<super::Unknown>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_CdpRuntimeEvent{identity: std::rc::Rc::new(()), f_method, f_params})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_method(&self)->crate::public_types::S_ba86900e0d27c44a415058cd1d94a93a4bf6909b14e1e868905a51513b53811d{self.0.borrow().f_method.clone()}
    pub fn f_params(&self)->super::ReadonlyDictionary<super::Unknown>{self.0.borrow().f_params.clone()}
}


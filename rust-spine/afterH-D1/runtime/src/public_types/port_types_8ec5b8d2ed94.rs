#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_PresetOption {
    identity: std::rc::Rc<()>,
    f_value: crate::wire::WireText,
    f_name: crate::wire::WireText,
    f_description: super::MaybeMissing<crate::wire::WireText>,
}
#[derive(Clone)] pub struct T_PresetOption(std::rc::Rc<std::cell::RefCell<D_PresetOption>>);
impl T_PresetOption {
    pub fn new(f_value: crate::wire::WireText, f_name: crate::wire::WireText, f_description: super::MaybeMissing<crate::wire::WireText>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_PresetOption{identity: std::rc::Rc::new(()), f_value, f_name, f_description})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_value(&self)->crate::wire::WireText{self.0.borrow().f_value.clone()}
    pub fn set_f_value(&self,value:crate::wire::WireText){self.0.borrow_mut().f_value=value;}
    pub fn f_name(&self)->crate::wire::WireText{self.0.borrow().f_name.clone()}
    pub fn set_f_name(&self,value:crate::wire::WireText){self.0.borrow_mut().f_name=value;}
    pub fn f_description(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_description.clone()}
    pub fn set_f_description(&self,value:super::MaybeMissing<crate::wire::WireText>){self.0.borrow_mut().f_description=value;}
}
pub struct F_PresetOption {
    f_value: crate::wire::WireText,
    f_name: crate::wire::WireText,
    f_description: super::MaybeMissing<crate::wire::WireText>,
}
impl F_PresetOption {
    pub fn new(f_value: crate::wire::WireText, f_name: crate::wire::WireText, f_description: super::MaybeMissing<crate::wire::WireText>)->Self{Self{f_value, f_name, f_description}}
    pub fn f_value(&self)->&crate::wire::WireText{&self.f_value}
    pub fn f_name(&self)->&crate::wire::WireText{&self.f_name}
    pub fn f_description(&self)->&super::MaybeMissing<crate::wire::WireText>{&self.f_description}
}

struct D_PermissionCatalog {
    identity: std::rc::Rc<()>,
    f_options: super::NativeArray<crate::public_types::port_types_8ec5b8d2ed94::T_PresetOption>,
    f_defaultOptions: super::NativeArray<crate::public_types::port_types_8ec5b8d2ed94::T_PresetOption>,
    f_defaultPreset: crate::wire::WireText,
}
#[derive(Clone)] pub struct T_PermissionCatalog(std::rc::Rc<std::cell::RefCell<D_PermissionCatalog>>);
impl T_PermissionCatalog {
    pub fn new(f_options: super::NativeArray<crate::public_types::port_types_8ec5b8d2ed94::T_PresetOption>, f_defaultOptions: super::NativeArray<crate::public_types::port_types_8ec5b8d2ed94::T_PresetOption>, f_defaultPreset: crate::wire::WireText)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_PermissionCatalog{identity: std::rc::Rc::new(()), f_options, f_defaultOptions, f_defaultPreset})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_options(&self)->super::NativeArray<crate::public_types::port_types_8ec5b8d2ed94::T_PresetOption>{self.0.borrow().f_options.clone()}
    pub fn set_f_options(&self,value:super::NativeArray<crate::public_types::port_types_8ec5b8d2ed94::T_PresetOption>){self.0.borrow_mut().f_options=value;}
    pub fn f_defaultOptions(&self)->super::NativeArray<crate::public_types::port_types_8ec5b8d2ed94::T_PresetOption>{self.0.borrow().f_defaultOptions.clone()}
    pub fn set_f_defaultOptions(&self,value:super::NativeArray<crate::public_types::port_types_8ec5b8d2ed94::T_PresetOption>){self.0.borrow_mut().f_defaultOptions=value;}
    pub fn f_defaultPreset(&self)->crate::wire::WireText{self.0.borrow().f_defaultPreset.clone()}
    pub fn set_f_defaultPreset(&self,value:crate::wire::WireText){self.0.borrow_mut().f_defaultPreset=value;}
}
pub struct F_PermissionCatalog {
    f_options: super::FrozenArray<super::Snapshot<crate::public_types::port_types_8ec5b8d2ed94::F_PresetOption>>,
    f_defaultOptions: super::FrozenArray<super::Snapshot<crate::public_types::port_types_8ec5b8d2ed94::F_PresetOption>>,
    f_defaultPreset: crate::wire::WireText,
}
impl F_PermissionCatalog {
    pub fn new(f_options: super::FrozenArray<super::Snapshot<crate::public_types::port_types_8ec5b8d2ed94::F_PresetOption>>, f_defaultOptions: super::FrozenArray<super::Snapshot<crate::public_types::port_types_8ec5b8d2ed94::F_PresetOption>>, f_defaultPreset: crate::wire::WireText)->Self{Self{f_options, f_defaultOptions, f_defaultPreset}}
    pub fn f_options(&self)->&super::FrozenArray<super::Snapshot<crate::public_types::port_types_8ec5b8d2ed94::F_PresetOption>>{&self.f_options}
    pub fn f_defaultOptions(&self)->&super::FrozenArray<super::Snapshot<crate::public_types::port_types_8ec5b8d2ed94::F_PresetOption>>{&self.f_defaultOptions}
    pub fn f_defaultPreset(&self)->&crate::wire::WireText{&self.f_defaultPreset}
}

struct D_PermissionSelection {
    identity: std::rc::Rc<()>,
    f_currentValue: crate::wire::WireText,
}
#[derive(Clone)] pub struct T_PermissionSelection(std::rc::Rc<std::cell::RefCell<D_PermissionSelection>>);
impl T_PermissionSelection {
    pub fn new(f_currentValue: crate::wire::WireText)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_PermissionSelection{identity: std::rc::Rc::new(()), f_currentValue})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_currentValue(&self)->crate::wire::WireText{self.0.borrow().f_currentValue.clone()}
    pub fn set_f_currentValue(&self,value:crate::wire::WireText){self.0.borrow_mut().f_currentValue=value;}
}
pub struct F_PermissionSelection {
    f_currentValue: crate::wire::WireText,
}
impl F_PermissionSelection {
    pub fn new(f_currentValue: crate::wire::WireText)->Self{Self{f_currentValue}}
    pub fn f_currentValue(&self)->&crate::wire::WireText{&self.f_currentValue}
}

struct D_PermissionPresetSetRequest {
    identity: std::rc::Rc<()>,
    f_sessionId: crate::brands::port_types_22a48cfd3f08::T_SessionId,
    f_preset: crate::wire::WireText,
}
#[derive(Clone)] pub struct T_PermissionPresetSetRequest(std::rc::Rc<std::cell::RefCell<D_PermissionPresetSetRequest>>);
impl T_PermissionPresetSetRequest {
    pub fn new(f_sessionId: crate::brands::port_types_22a48cfd3f08::T_SessionId, f_preset: crate::wire::WireText)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_PermissionPresetSetRequest{identity: std::rc::Rc::new(()), f_sessionId, f_preset})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_sessionId(&self)->crate::brands::port_types_22a48cfd3f08::T_SessionId{self.0.borrow().f_sessionId.clone()}
    pub fn f_preset(&self)->crate::wire::WireText{self.0.borrow().f_preset.clone()}
}
pub struct F_PermissionPresetSetRequest {
    f_sessionId: crate::brands::port_types_22a48cfd3f08::T_SessionId,
    f_preset: crate::wire::WireText,
}
impl F_PermissionPresetSetRequest {
    pub fn new(f_sessionId: crate::brands::port_types_22a48cfd3f08::T_SessionId, f_preset: crate::wire::WireText)->Self{Self{f_sessionId, f_preset}}
    pub fn f_sessionId(&self)->&crate::brands::port_types_22a48cfd3f08::T_SessionId{&self.f_sessionId}
    pub fn f_preset(&self)->&crate::wire::WireText{&self.f_preset}
}


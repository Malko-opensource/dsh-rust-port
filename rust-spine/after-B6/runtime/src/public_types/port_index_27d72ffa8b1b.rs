#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_Config {
    identity: std::rc::Rc<()>,
    f_presets: super::Dictionary<crate::public_types::port_index_27d72ffa8b1b::T_PresetSpec>,
    f_defaultPreset: super::Reader<super::M_get, super::MaybeUndefined<crate::wire::WireText>>,
}
#[derive(Clone)] pub struct T_Config(std::rc::Rc<std::cell::RefCell<D_Config>>);
impl T_Config {
    pub fn new(f_presets: super::Dictionary<crate::public_types::port_index_27d72ffa8b1b::T_PresetSpec>, f_defaultPreset: super::Reader<super::M_get, super::MaybeUndefined<crate::wire::WireText>>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_Config{identity: std::rc::Rc::new(()), f_presets, f_defaultPreset})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_presets(&self)->super::Dictionary<crate::public_types::port_index_27d72ffa8b1b::T_PresetSpec>{self.0.borrow().f_presets.clone()}
    pub fn set_f_presets(&self,value:super::Dictionary<crate::public_types::port_index_27d72ffa8b1b::T_PresetSpec>){self.0.borrow_mut().f_presets=value;}
    pub fn f_defaultPreset(&self)->super::Reader<super::M_get, super::MaybeUndefined<crate::wire::WireText>>{self.0.borrow().f_defaultPreset.clone()}
    pub fn set_f_defaultPreset(&self,value:super::Reader<super::M_get, super::MaybeUndefined<crate::wire::WireText>>){self.0.borrow_mut().f_defaultPreset=value;}
}

struct D_PresetSpec {
    identity: std::rc::Rc<()>,
    f_sandbox: crate::contracts::port_index_445cce11aec6::T_SandboxMode,
    f_approval: crate::contracts::port_index_0f5386d38af1::T_ApprovalPolicy,
    f_name: super::MaybeMissing<crate::wire::WireText>,
    f_description: super::MaybeMissing<crate::wire::WireText>,
}
#[derive(Clone)] pub struct T_PresetSpec(std::rc::Rc<std::cell::RefCell<D_PresetSpec>>);
impl T_PresetSpec {
    pub fn new(f_sandbox: crate::contracts::port_index_445cce11aec6::T_SandboxMode, f_approval: crate::contracts::port_index_0f5386d38af1::T_ApprovalPolicy, f_name: super::MaybeMissing<crate::wire::WireText>, f_description: super::MaybeMissing<crate::wire::WireText>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_PresetSpec{identity: std::rc::Rc::new(()), f_sandbox, f_approval, f_name, f_description})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_sandbox(&self)->crate::contracts::port_index_445cce11aec6::T_SandboxMode{self.0.borrow().f_sandbox.clone()}
    pub fn set_f_sandbox(&self,value:crate::contracts::port_index_445cce11aec6::T_SandboxMode){self.0.borrow_mut().f_sandbox=value;}
    pub fn f_approval(&self)->crate::contracts::port_index_0f5386d38af1::T_ApprovalPolicy{self.0.borrow().f_approval.clone()}
    pub fn set_f_approval(&self,value:crate::contracts::port_index_0f5386d38af1::T_ApprovalPolicy){self.0.borrow_mut().f_approval=value;}
    pub fn f_name(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_name.clone()}
    pub fn set_f_name(&self,value:super::MaybeMissing<crate::wire::WireText>){self.0.borrow_mut().f_name=value;}
    pub fn f_description(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_description.clone()}
    pub fn set_f_description(&self,value:super::MaybeMissing<crate::wire::WireText>){self.0.borrow_mut().f_description=value;}
}
pub struct F_PresetSpec {
    f_sandbox: crate::contracts::port_index_445cce11aec6::T_SandboxMode,
    f_approval: crate::contracts::port_index_0f5386d38af1::T_ApprovalPolicy,
    f_name: super::MaybeMissing<crate::wire::WireText>,
    f_description: super::MaybeMissing<crate::wire::WireText>,
}
impl F_PresetSpec {
    pub fn new(f_sandbox: crate::contracts::port_index_445cce11aec6::T_SandboxMode, f_approval: crate::contracts::port_index_0f5386d38af1::T_ApprovalPolicy, f_name: super::MaybeMissing<crate::wire::WireText>, f_description: super::MaybeMissing<crate::wire::WireText>)->Self{Self{f_sandbox, f_approval, f_name, f_description}}
    pub fn f_sandbox(&self)->&crate::contracts::port_index_445cce11aec6::T_SandboxMode{&self.f_sandbox}
    pub fn f_approval(&self)->&crate::contracts::port_index_0f5386d38af1::T_ApprovalPolicy{&self.f_approval}
    pub fn f_name(&self)->&super::MaybeMissing<crate::wire::WireText>{&self.f_name}
    pub fn f_description(&self)->&super::MaybeMissing<crate::wire::WireText>{&self.f_description}
}


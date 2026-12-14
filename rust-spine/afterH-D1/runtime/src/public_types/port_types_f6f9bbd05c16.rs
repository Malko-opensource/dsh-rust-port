#![allow(non_snake_case,non_camel_case_types,dead_code)]

pub type T_PluginFiberPhase = super::Nullable<crate::public_types::S_15e94290d3a3a091e411926d53b40f6cb7849e735d64392da1db57e7922b8a4c>;

struct D_PluginInventoryEntry {
    identity: std::rc::Rc<()>,
    f_entryId: crate::brands::port_types_f6f9bbd05c16::T_PluginEntryId,
    f_moduleName: crate::wire::WireText,
    f_meta: super::MaybeMissing<crate::public_types::port_types_7f323fe93dec::T_PluginLocalizedMeta>,
    f_enabled: bool,
    f_fiberPhase: crate::public_types::port_types_f6f9bbd05c16::T_PluginFiberPhase,
    f_diagnostic: super::MaybeMissing<crate::wire::WireText>,
}
#[derive(Clone)] pub struct T_PluginInventoryEntry(std::rc::Rc<std::cell::RefCell<D_PluginInventoryEntry>>);
impl T_PluginInventoryEntry {
    pub fn new(f_entryId: crate::brands::port_types_f6f9bbd05c16::T_PluginEntryId, f_moduleName: crate::wire::WireText, f_meta: super::MaybeMissing<crate::public_types::port_types_7f323fe93dec::T_PluginLocalizedMeta>, f_enabled: bool, f_fiberPhase: crate::public_types::port_types_f6f9bbd05c16::T_PluginFiberPhase, f_diagnostic: super::MaybeMissing<crate::wire::WireText>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_PluginInventoryEntry{identity: std::rc::Rc::new(()), f_entryId, f_moduleName, f_meta, f_enabled, f_fiberPhase, f_diagnostic})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_entryId(&self)->crate::brands::port_types_f6f9bbd05c16::T_PluginEntryId{self.0.borrow().f_entryId.clone()}
    pub fn f_moduleName(&self)->crate::wire::WireText{self.0.borrow().f_moduleName.clone()}
    pub fn f_meta(&self)->super::MaybeMissing<crate::public_types::port_types_7f323fe93dec::T_PluginLocalizedMeta>{self.0.borrow().f_meta.clone()}
    pub fn f_enabled(&self)->bool{self.0.borrow().f_enabled.clone()}
    pub fn f_fiberPhase(&self)->crate::public_types::port_types_f6f9bbd05c16::T_PluginFiberPhase{self.0.borrow().f_fiberPhase.clone()}
    pub fn f_diagnostic(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_diagnostic.clone()}
}

#[derive(Clone)] pub enum U_PresetPluginEnablement_0 { V0(bool), V1(crate::public_types::S_199d99aec85eb428931d1fea815ab3c103b778f0c1ebd7f5dd76a11dc79307cf) }

pub enum R_U_PresetPluginEnablement_0 { V0(bool), V1(crate::public_types::S_199d99aec85eb428931d1fea815ab3c103b778f0c1ebd7f5dd76a11dc79307cf) }

pub type T_PresetPluginEnablement = crate::public_types::port_types_f6f9bbd05c16::U_PresetPluginEnablement_0;

struct D_AgentPresetPluginRow {
    identity: std::rc::Rc<()>,
    f_entryId: super::Nullable<crate::wire::WireText>,
    f_moduleName: crate::wire::WireText,
    f_meta: super::MaybeMissing<crate::public_types::port_types_7f323fe93dec::T_PluginLocalizedMeta>,
    f_enabled: crate::public_types::port_types_f6f9bbd05c16::T_PresetPluginEnablement,
    f_condition: super::MaybeMissing<crate::wire::WireText>,
    f_fiberPhase: crate::public_types::port_types_f6f9bbd05c16::T_PluginFiberPhase,
}
#[derive(Clone)] pub struct T_AgentPresetPluginRow(std::rc::Rc<std::cell::RefCell<D_AgentPresetPluginRow>>);
impl T_AgentPresetPluginRow {
    pub fn new(f_entryId: super::Nullable<crate::wire::WireText>, f_moduleName: crate::wire::WireText, f_meta: super::MaybeMissing<crate::public_types::port_types_7f323fe93dec::T_PluginLocalizedMeta>, f_enabled: crate::public_types::port_types_f6f9bbd05c16::T_PresetPluginEnablement, f_condition: super::MaybeMissing<crate::wire::WireText>, f_fiberPhase: crate::public_types::port_types_f6f9bbd05c16::T_PluginFiberPhase)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_AgentPresetPluginRow{identity: std::rc::Rc::new(()), f_entryId, f_moduleName, f_meta, f_enabled, f_condition, f_fiberPhase})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_entryId(&self)->super::Nullable<crate::wire::WireText>{self.0.borrow().f_entryId.clone()}
    pub fn f_moduleName(&self)->crate::wire::WireText{self.0.borrow().f_moduleName.clone()}
    pub fn f_meta(&self)->super::MaybeMissing<crate::public_types::port_types_7f323fe93dec::T_PluginLocalizedMeta>{self.0.borrow().f_meta.clone()}
    pub fn f_enabled(&self)->crate::public_types::port_types_f6f9bbd05c16::T_PresetPluginEnablement{self.0.borrow().f_enabled.clone()}
    pub fn f_condition(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_condition.clone()}
    pub fn f_fiberPhase(&self)->crate::public_types::port_types_f6f9bbd05c16::T_PluginFiberPhase{self.0.borrow().f_fiberPhase.clone()}
}

struct D_AgentPresetPluginGroup {
    identity: std::rc::Rc<()>,
    f_id: crate::wire::WireText,
    f_name: super::MaybeMissing<crate::wire::WireText>,
    f_isDefault: bool,
    f_broken: super::MaybeMissing<crate::wire::WireText>,
    f_rows: super::ReadonlyArray<crate::public_types::port_types_f6f9bbd05c16::T_AgentPresetPluginRow>,
}
#[derive(Clone)] pub struct T_AgentPresetPluginGroup(std::rc::Rc<std::cell::RefCell<D_AgentPresetPluginGroup>>);
impl T_AgentPresetPluginGroup {
    pub fn new(f_id: crate::wire::WireText, f_name: super::MaybeMissing<crate::wire::WireText>, f_isDefault: bool, f_broken: super::MaybeMissing<crate::wire::WireText>, f_rows: super::ReadonlyArray<crate::public_types::port_types_f6f9bbd05c16::T_AgentPresetPluginRow>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_AgentPresetPluginGroup{identity: std::rc::Rc::new(()), f_id, f_name, f_isDefault, f_broken, f_rows})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_id(&self)->crate::wire::WireText{self.0.borrow().f_id.clone()}
    pub fn f_name(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_name.clone()}
    pub fn f_isDefault(&self)->bool{self.0.borrow().f_isDefault.clone()}
    pub fn f_broken(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_broken.clone()}
    pub fn f_rows(&self)->super::ReadonlyArray<crate::public_types::port_types_f6f9bbd05c16::T_AgentPresetPluginRow>{self.0.borrow().f_rows.clone()}
}

struct D_PluginInventorySnapshot {
    identity: std::rc::Rc<()>,
    f_managementAvailable: super::MaybeMissing<bool>,
    f_entries: super::ReadonlyArray<crate::public_types::port_types_f6f9bbd05c16::T_PluginInventoryEntry>,
    f_agentPresets: super::MaybeMissing<super::ReadonlyArray<crate::public_types::port_types_f6f9bbd05c16::T_AgentPresetPluginGroup>>,
}
#[derive(Clone)] pub struct T_PluginInventorySnapshot(std::rc::Rc<std::cell::RefCell<D_PluginInventorySnapshot>>);
impl T_PluginInventorySnapshot {
    pub fn new(f_managementAvailable: super::MaybeMissing<bool>, f_entries: super::ReadonlyArray<crate::public_types::port_types_f6f9bbd05c16::T_PluginInventoryEntry>, f_agentPresets: super::MaybeMissing<super::ReadonlyArray<crate::public_types::port_types_f6f9bbd05c16::T_AgentPresetPluginGroup>>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_PluginInventorySnapshot{identity: std::rc::Rc::new(()), f_managementAvailable, f_entries, f_agentPresets})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_managementAvailable(&self)->super::MaybeMissing<bool>{self.0.borrow().f_managementAvailable.clone()}
    pub fn f_entries(&self)->super::ReadonlyArray<crate::public_types::port_types_f6f9bbd05c16::T_PluginInventoryEntry>{self.0.borrow().f_entries.clone()}
    pub fn f_agentPresets(&self)->super::MaybeMissing<super::ReadonlyArray<crate::public_types::port_types_f6f9bbd05c16::T_AgentPresetPluginGroup>>{self.0.borrow().f_agentPresets.clone()}
}

pub use crate::brands::port_types_f6f9bbd05c16::T_PluginEntryId as T_PluginEntryId;


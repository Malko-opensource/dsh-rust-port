#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_SessionState {
    identity: std::rc::Rc<()>,
    f_cursor: f64,
    f_active: bool,
    f_running: bool,
    f_queue: super::Nullable<super::ReadonlyArray<crate::public_types::port_types_bff8ad47a5fd::T_SessionQueuedItem>>,
    f_pendingInput: super::ReadonlyArray<crate::contracts::port_types_bff8ad47a5fd::T_SessionPendingInput>,
}
#[derive(Clone)] pub struct T_SessionState(std::rc::Rc<std::cell::RefCell<D_SessionState>>);
impl T_SessionState {
    pub fn new(f_cursor: f64, f_active: bool, f_running: bool, f_queue: super::Nullable<super::ReadonlyArray<crate::public_types::port_types_bff8ad47a5fd::T_SessionQueuedItem>>, f_pendingInput: super::ReadonlyArray<crate::contracts::port_types_bff8ad47a5fd::T_SessionPendingInput>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_SessionState{identity: std::rc::Rc::new(()), f_cursor, f_active, f_running, f_queue, f_pendingInput})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_cursor(&self)->f64{self.0.borrow().f_cursor.clone()}
    pub fn f_active(&self)->bool{self.0.borrow().f_active.clone()}
    pub fn f_running(&self)->bool{self.0.borrow().f_running.clone()}
    pub fn f_queue(&self)->super::Nullable<super::ReadonlyArray<crate::public_types::port_types_bff8ad47a5fd::T_SessionQueuedItem>>{self.0.borrow().f_queue.clone()}
    pub fn f_pendingInput(&self)->super::ReadonlyArray<crate::contracts::port_types_bff8ad47a5fd::T_SessionPendingInput>{self.0.borrow().f_pendingInput.clone()}
}

struct D_SessionQueuedItem {
    identity: std::rc::Rc<()>,
    f_id: crate::brands::port_brand_11ab5567af1f::T_MessageId,
    f_placement: crate::public_types::S_0ffb4529398778a8df845ac901e5f4c7611e9d745e478f1786b5018d2a9eaff2,
    f_rpcId: super::MaybeMissing<crate::public_types::port_types_bff8ad47a5fd::T_SessionRequestId>,
    f_content: super::ReadonlyArray<crate::public_types::port_index_a7bd09005718::T_JsonValue>,
}
#[derive(Clone)] pub struct T_SessionQueuedItem(std::rc::Rc<std::cell::RefCell<D_SessionQueuedItem>>);
impl T_SessionQueuedItem {
    pub fn new(f_id: crate::brands::port_brand_11ab5567af1f::T_MessageId, f_placement: crate::public_types::S_0ffb4529398778a8df845ac901e5f4c7611e9d745e478f1786b5018d2a9eaff2, f_rpcId: super::MaybeMissing<crate::public_types::port_types_bff8ad47a5fd::T_SessionRequestId>, f_content: super::ReadonlyArray<crate::public_types::port_index_a7bd09005718::T_JsonValue>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_SessionQueuedItem{identity: std::rc::Rc::new(()), f_id, f_placement, f_rpcId, f_content})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_id(&self)->crate::brands::port_brand_11ab5567af1f::T_MessageId{self.0.borrow().f_id.clone()}
    pub fn f_placement(&self)->crate::public_types::S_0ffb4529398778a8df845ac901e5f4c7611e9d745e478f1786b5018d2a9eaff2{self.0.borrow().f_placement.clone()}
    pub fn f_rpcId(&self)->super::MaybeMissing<crate::public_types::port_types_bff8ad47a5fd::T_SessionRequestId>{self.0.borrow().f_rpcId.clone()}
    pub fn f_content(&self)->super::ReadonlyArray<crate::public_types::port_index_a7bd09005718::T_JsonValue>{self.0.borrow().f_content.clone()}
}

pub type T_SessionRequestId = crate::brand::BrandedString<super::B_5b2d1c68e0123d839a87795215263367f02c83c049b7d3c9697236d8064d5950>;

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

struct B_N_PromptContentPart_3 {
    identity: std::rc::Rc<()>,
    f_type: crate::public_types::S_66a844ce6e5f9b5c99604c8d1a8ddebf2b7b2c55f1e50f91207bd118b51d7db2,
    f_receiptId: crate::brand::BrandedString<super::B_e7cabb8dc91b285e107832a2cccc52300b2cf2ba2108b313e56d062cdd3a40c3>,
}
#[derive(Clone)] pub struct N_PromptContentPart_3(std::rc::Rc<std::cell::RefCell<B_N_PromptContentPart_3>>);
impl N_PromptContentPart_3 {
    pub fn new(f_type: crate::public_types::S_66a844ce6e5f9b5c99604c8d1a8ddebf2b7b2c55f1e50f91207bd118b51d7db2, f_receiptId: crate::brand::BrandedString<super::B_e7cabb8dc91b285e107832a2cccc52300b2cf2ba2108b313e56d062cdd3a40c3>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_PromptContentPart_3{identity: std::rc::Rc::new(()), f_type, f_receiptId})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_type(&self)->crate::public_types::S_66a844ce6e5f9b5c99604c8d1a8ddebf2b7b2c55f1e50f91207bd118b51d7db2{self.0.borrow().f_type.clone()}
    pub fn f_receiptId(&self)->crate::brand::BrandedString<super::B_e7cabb8dc91b285e107832a2cccc52300b2cf2ba2108b313e56d062cdd3a40c3>{self.0.borrow().f_receiptId.clone()}
}
pub struct Z_N_PromptContentPart_3 {
    f_type: crate::public_types::S_66a844ce6e5f9b5c99604c8d1a8ddebf2b7b2c55f1e50f91207bd118b51d7db2,
    f_receiptId: crate::brand::BrandedString<super::B_e7cabb8dc91b285e107832a2cccc52300b2cf2ba2108b313e56d062cdd3a40c3>,
}
impl Z_N_PromptContentPart_3 {
    pub fn new(f_type: crate::public_types::S_66a844ce6e5f9b5c99604c8d1a8ddebf2b7b2c55f1e50f91207bd118b51d7db2, f_receiptId: crate::brand::BrandedString<super::B_e7cabb8dc91b285e107832a2cccc52300b2cf2ba2108b313e56d062cdd3a40c3>)->Self{Self{f_type, f_receiptId}}
    pub fn f_type(&self)->&crate::public_types::S_66a844ce6e5f9b5c99604c8d1a8ddebf2b7b2c55f1e50f91207bd118b51d7db2{&self.f_type}
    pub fn f_receiptId(&self)->&crate::brand::BrandedString<super::B_e7cabb8dc91b285e107832a2cccc52300b2cf2ba2108b313e56d062cdd3a40c3>{&self.f_receiptId}
}

#[derive(Clone)] pub enum U_PromptContentPart_0 { V0(crate::public_types::port_types_bff8ad47a5fd::N_PromptContentPart_1), V1(crate::public_types::port_types_bff8ad47a5fd::N_PromptContentPart_2), V2(crate::public_types::port_types_bff8ad47a5fd::N_PromptContentPart_3) }

pub enum R_U_PromptContentPart_0 { V0(super::Snapshot<crate::public_types::port_types_bff8ad47a5fd::Z_N_PromptContentPart_1>), V1(super::Snapshot<crate::public_types::port_types_bff8ad47a5fd::Z_N_PromptContentPart_2>), V2(super::Snapshot<crate::public_types::port_types_bff8ad47a5fd::Z_N_PromptContentPart_3>) }

pub type T_PromptContentPart = crate::public_types::port_types_bff8ad47a5fd::U_PromptContentPart_0;

struct D_ModelCatalogModel {
    identity: std::rc::Rc<()>,
    f_id: crate::wire::WireText,
    f_name: crate::wire::WireText,
    f_description: super::MaybeMissing<crate::wire::WireText>,
    f_reasoning: super::MaybeMissing<crate::public_types::port_types_bff8ad47a5fd::T_ModelReasoning>,
    f_badge: super::MaybeMissing<crate::public_types::port_types_bc0471a62bde::T_LlmModelBadge>,
}
#[derive(Clone)] pub struct T_ModelCatalogModel(std::rc::Rc<std::cell::RefCell<D_ModelCatalogModel>>);
impl T_ModelCatalogModel {
    pub fn new(f_id: crate::wire::WireText, f_name: crate::wire::WireText, f_description: super::MaybeMissing<crate::wire::WireText>, f_reasoning: super::MaybeMissing<crate::public_types::port_types_bff8ad47a5fd::T_ModelReasoning>, f_badge: super::MaybeMissing<crate::public_types::port_types_bc0471a62bde::T_LlmModelBadge>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_ModelCatalogModel{identity: std::rc::Rc::new(()), f_id, f_name, f_description, f_reasoning, f_badge})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_id(&self)->crate::wire::WireText{self.0.borrow().f_id.clone()}
    pub fn f_name(&self)->crate::wire::WireText{self.0.borrow().f_name.clone()}
    pub fn f_description(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_description.clone()}
    pub fn f_reasoning(&self)->super::MaybeMissing<crate::public_types::port_types_bff8ad47a5fd::T_ModelReasoning>{self.0.borrow().f_reasoning.clone()}
    pub fn f_badge(&self)->super::MaybeMissing<crate::public_types::port_types_bc0471a62bde::T_LlmModelBadge>{self.0.borrow().f_badge.clone()}
}

struct D_ModelReasoning {
    identity: std::rc::Rc<()>,
    f_efforts: super::ReadonlyArray<crate::public_types::port_types_bff8ad47a5fd::T_ModelReasoningEffort>,
    f_defaultEffort: super::MaybeMissing<crate::wire::WireText>,
}
#[derive(Clone)] pub struct T_ModelReasoning(std::rc::Rc<std::cell::RefCell<D_ModelReasoning>>);
impl T_ModelReasoning {
    pub fn new(f_efforts: super::ReadonlyArray<crate::public_types::port_types_bff8ad47a5fd::T_ModelReasoningEffort>, f_defaultEffort: super::MaybeMissing<crate::wire::WireText>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_ModelReasoning{identity: std::rc::Rc::new(()), f_efforts, f_defaultEffort})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_efforts(&self)->super::ReadonlyArray<crate::public_types::port_types_bff8ad47a5fd::T_ModelReasoningEffort>{self.0.borrow().f_efforts.clone()}
    pub fn f_defaultEffort(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_defaultEffort.clone()}
}
pub struct F_ModelReasoning {
    f_efforts: super::FrozenArray<super::Snapshot<crate::public_types::port_types_bff8ad47a5fd::F_ModelReasoningEffort>>,
    f_defaultEffort: super::MaybeMissing<crate::wire::WireText>,
}
impl F_ModelReasoning {
    pub fn new(f_efforts: super::FrozenArray<super::Snapshot<crate::public_types::port_types_bff8ad47a5fd::F_ModelReasoningEffort>>, f_defaultEffort: super::MaybeMissing<crate::wire::WireText>)->Self{Self{f_efforts, f_defaultEffort}}
    pub fn f_efforts(&self)->&super::FrozenArray<super::Snapshot<crate::public_types::port_types_bff8ad47a5fd::F_ModelReasoningEffort>>{&self.f_efforts}
    pub fn f_defaultEffort(&self)->&super::MaybeMissing<crate::wire::WireText>{&self.f_defaultEffort}
}

struct D_ModelReasoningEffort {
    identity: std::rc::Rc<()>,
    f_id: crate::wire::WireText,
    f_name: crate::wire::WireText,
    f_description: super::MaybeMissing<crate::wire::WireText>,
}
#[derive(Clone)] pub struct T_ModelReasoningEffort(std::rc::Rc<std::cell::RefCell<D_ModelReasoningEffort>>);
impl T_ModelReasoningEffort {
    pub fn new(f_id: crate::wire::WireText, f_name: crate::wire::WireText, f_description: super::MaybeMissing<crate::wire::WireText>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_ModelReasoningEffort{identity: std::rc::Rc::new(()), f_id, f_name, f_description})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_id(&self)->crate::wire::WireText{self.0.borrow().f_id.clone()}
    pub fn f_name(&self)->crate::wire::WireText{self.0.borrow().f_name.clone()}
    pub fn f_description(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_description.clone()}
}
pub struct F_ModelReasoningEffort {
    f_id: crate::wire::WireText,
    f_name: crate::wire::WireText,
    f_description: super::MaybeMissing<crate::wire::WireText>,
}
impl F_ModelReasoningEffort {
    pub fn new(f_id: crate::wire::WireText, f_name: crate::wire::WireText, f_description: super::MaybeMissing<crate::wire::WireText>)->Self{Self{f_id, f_name, f_description}}
    pub fn f_id(&self)->&crate::wire::WireText{&self.f_id}
    pub fn f_name(&self)->&crate::wire::WireText{&self.f_name}
    pub fn f_description(&self)->&super::MaybeMissing<crate::wire::WireText>{&self.f_description}
}

struct D_ModelProviderGroup {
    identity: std::rc::Rc<()>,
    f_id: crate::wire::WireText,
    f_name: crate::wire::WireText,
    f_models: super::ReadonlyArray<crate::public_types::port_types_bff8ad47a5fd::T_ModelCatalogModel>,
}
#[derive(Clone)] pub struct T_ModelProviderGroup(std::rc::Rc<std::cell::RefCell<D_ModelProviderGroup>>);
impl T_ModelProviderGroup {
    pub fn new(f_id: crate::wire::WireText, f_name: crate::wire::WireText, f_models: super::ReadonlyArray<crate::public_types::port_types_bff8ad47a5fd::T_ModelCatalogModel>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_ModelProviderGroup{identity: std::rc::Rc::new(()), f_id, f_name, f_models})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_id(&self)->crate::wire::WireText{self.0.borrow().f_id.clone()}
    pub fn f_name(&self)->crate::wire::WireText{self.0.borrow().f_name.clone()}
    pub fn f_models(&self)->super::ReadonlyArray<crate::public_types::port_types_bff8ad47a5fd::T_ModelCatalogModel>{self.0.borrow().f_models.clone()}
}

struct D_ModelCatalog {
    identity: std::rc::Rc<()>,
    f_default: crate::public_types::port_types_bff8ad47a5fd::T_ModelSelection,
    f_routableProviders: super::ReadonlyArray<crate::wire::WireText>,
    f_groups: super::ReadonlyArray<crate::public_types::port_types_bff8ad47a5fd::T_ModelProviderGroup>,
    f_failures: super::ReadonlyArray<crate::public_types::port_types_bff8ad47a5fd::T_ModelCatalogFailure>,
}
#[derive(Clone)] pub struct T_ModelCatalog(std::rc::Rc<std::cell::RefCell<D_ModelCatalog>>);
impl T_ModelCatalog {
    pub fn new(f_default: crate::public_types::port_types_bff8ad47a5fd::T_ModelSelection, f_routableProviders: super::ReadonlyArray<crate::wire::WireText>, f_groups: super::ReadonlyArray<crate::public_types::port_types_bff8ad47a5fd::T_ModelProviderGroup>, f_failures: super::ReadonlyArray<crate::public_types::port_types_bff8ad47a5fd::T_ModelCatalogFailure>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_ModelCatalog{identity: std::rc::Rc::new(()), f_default, f_routableProviders, f_groups, f_failures})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_default(&self)->crate::public_types::port_types_bff8ad47a5fd::T_ModelSelection{self.0.borrow().f_default.clone()}
    pub fn f_routableProviders(&self)->super::ReadonlyArray<crate::wire::WireText>{self.0.borrow().f_routableProviders.clone()}
    pub fn f_groups(&self)->super::ReadonlyArray<crate::public_types::port_types_bff8ad47a5fd::T_ModelProviderGroup>{self.0.borrow().f_groups.clone()}
    pub fn f_failures(&self)->super::ReadonlyArray<crate::public_types::port_types_bff8ad47a5fd::T_ModelCatalogFailure>{self.0.borrow().f_failures.clone()}
}

struct D_ModelSelection {
    identity: std::rc::Rc<()>,
    f_provider: crate::wire::WireText,
    f_model: crate::wire::WireText,
    f_reasoningEffort: super::MaybeMissing<crate::wire::WireText>,
}
#[derive(Clone)] pub struct T_ModelSelection(std::rc::Rc<std::cell::RefCell<D_ModelSelection>>);
impl T_ModelSelection {
    pub fn new(f_provider: crate::wire::WireText, f_model: crate::wire::WireText, f_reasoningEffort: super::MaybeMissing<crate::wire::WireText>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_ModelSelection{identity: std::rc::Rc::new(()), f_provider, f_model, f_reasoningEffort})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_provider(&self)->crate::wire::WireText{self.0.borrow().f_provider.clone()}
    pub fn f_model(&self)->crate::wire::WireText{self.0.borrow().f_model.clone()}
    pub fn f_reasoningEffort(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_reasoningEffort.clone()}
}
pub struct F_ModelSelection {
    f_provider: crate::wire::WireText,
    f_model: crate::wire::WireText,
    f_reasoningEffort: super::MaybeMissing<crate::wire::WireText>,
}
impl F_ModelSelection {
    pub fn new(f_provider: crate::wire::WireText, f_model: crate::wire::WireText, f_reasoningEffort: super::MaybeMissing<crate::wire::WireText>)->Self{Self{f_provider, f_model, f_reasoningEffort}}
    pub fn f_provider(&self)->&crate::wire::WireText{&self.f_provider}
    pub fn f_model(&self)->&crate::wire::WireText{&self.f_model}
    pub fn f_reasoningEffort(&self)->&super::MaybeMissing<crate::wire::WireText>{&self.f_reasoningEffort}
}

struct D_ModelCatalogFailure {
    identity: std::rc::Rc<()>,
    f_id: crate::wire::WireText,
    f_name: crate::wire::WireText,
    f_message: crate::wire::WireText,
}
#[derive(Clone)] pub struct T_ModelCatalogFailure(std::rc::Rc<std::cell::RefCell<D_ModelCatalogFailure>>);
impl T_ModelCatalogFailure {
    pub fn new(f_id: crate::wire::WireText, f_name: crate::wire::WireText, f_message: crate::wire::WireText)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_ModelCatalogFailure{identity: std::rc::Rc::new(()), f_id, f_name, f_message})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_id(&self)->crate::wire::WireText{self.0.borrow().f_id.clone()}
    pub fn f_name(&self)->crate::wire::WireText{self.0.borrow().f_name.clone()}
    pub fn f_message(&self)->crate::wire::WireText{self.0.borrow().f_message.clone()}
}
pub struct F_ModelCatalogFailure {
    f_id: crate::wire::WireText,
    f_name: crate::wire::WireText,
    f_message: crate::wire::WireText,
}
impl F_ModelCatalogFailure {
    pub fn new(f_id: crate::wire::WireText, f_name: crate::wire::WireText, f_message: crate::wire::WireText)->Self{Self{f_id, f_name, f_message}}
    pub fn f_id(&self)->&crate::wire::WireText{&self.f_id}
    pub fn f_name(&self)->&crate::wire::WireText{&self.f_name}
    pub fn f_message(&self)->&crate::wire::WireText{&self.f_message}
}

struct D_SessionPromptRequest {
    identity: std::rc::Rc<()>,
    f_requestId: crate::public_types::port_types_bff8ad47a5fd::T_SessionRequestId,
    f_sessionId: crate::brands::port_types_22a48cfd3f08::T_SessionId,
    f_mode: crate::public_types::S_ca2f4dc3c287310fa0ec2be06cd9986efad6bb39b1c81733ca531418f0c3c4d8,
    f_content: super::ReadonlyArray<crate::public_types::port_types_bff8ad47a5fd::T_PromptContentPart>,
    f_clientTimeZone: super::MaybeMissing<crate::wire::WireText>,
}
#[derive(Clone)] pub struct T_SessionPromptRequest(std::rc::Rc<std::cell::RefCell<D_SessionPromptRequest>>);
impl T_SessionPromptRequest {
    pub fn new(f_requestId: crate::public_types::port_types_bff8ad47a5fd::T_SessionRequestId, f_sessionId: crate::brands::port_types_22a48cfd3f08::T_SessionId, f_mode: crate::public_types::S_ca2f4dc3c287310fa0ec2be06cd9986efad6bb39b1c81733ca531418f0c3c4d8, f_content: super::ReadonlyArray<crate::public_types::port_types_bff8ad47a5fd::T_PromptContentPart>, f_clientTimeZone: super::MaybeMissing<crate::wire::WireText>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_SessionPromptRequest{identity: std::rc::Rc::new(()), f_requestId, f_sessionId, f_mode, f_content, f_clientTimeZone})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_requestId(&self)->crate::public_types::port_types_bff8ad47a5fd::T_SessionRequestId{self.0.borrow().f_requestId.clone()}
    pub fn f_sessionId(&self)->crate::brands::port_types_22a48cfd3f08::T_SessionId{self.0.borrow().f_sessionId.clone()}
    pub fn f_mode(&self)->crate::public_types::S_ca2f4dc3c287310fa0ec2be06cd9986efad6bb39b1c81733ca531418f0c3c4d8{self.0.borrow().f_mode.clone()}
    pub fn f_content(&self)->super::ReadonlyArray<crate::public_types::port_types_bff8ad47a5fd::T_PromptContentPart>{self.0.borrow().f_content.clone()}
    pub fn f_clientTimeZone(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_clientTimeZone.clone()}
}
pub struct F_SessionPromptRequest {
    f_requestId: crate::public_types::port_types_bff8ad47a5fd::T_SessionRequestId,
    f_sessionId: crate::brands::port_types_22a48cfd3f08::T_SessionId,
    f_mode: crate::public_types::S_ca2f4dc3c287310fa0ec2be06cd9986efad6bb39b1c81733ca531418f0c3c4d8,
    f_content: super::FrozenArray<crate::public_types::port_types_bff8ad47a5fd::R_U_PromptContentPart_0>,
    f_clientTimeZone: super::MaybeMissing<crate::wire::WireText>,
}
impl F_SessionPromptRequest {
    pub fn new(f_requestId: crate::public_types::port_types_bff8ad47a5fd::T_SessionRequestId, f_sessionId: crate::brands::port_types_22a48cfd3f08::T_SessionId, f_mode: crate::public_types::S_ca2f4dc3c287310fa0ec2be06cd9986efad6bb39b1c81733ca531418f0c3c4d8, f_content: super::FrozenArray<crate::public_types::port_types_bff8ad47a5fd::R_U_PromptContentPart_0>, f_clientTimeZone: super::MaybeMissing<crate::wire::WireText>)->Self{Self{f_requestId, f_sessionId, f_mode, f_content, f_clientTimeZone}}
    pub fn f_requestId(&self)->&crate::public_types::port_types_bff8ad47a5fd::T_SessionRequestId{&self.f_requestId}
    pub fn f_sessionId(&self)->&crate::brands::port_types_22a48cfd3f08::T_SessionId{&self.f_sessionId}
    pub fn f_mode(&self)->&crate::public_types::S_ca2f4dc3c287310fa0ec2be06cd9986efad6bb39b1c81733ca531418f0c3c4d8{&self.f_mode}
    pub fn f_content(&self)->&super::FrozenArray<crate::public_types::port_types_bff8ad47a5fd::R_U_PromptContentPart_0>{&self.f_content}
    pub fn f_clientTimeZone(&self)->&super::MaybeMissing<crate::wire::WireText>{&self.f_clientTimeZone}
}

struct D_SessionWaitValue {
    identity: std::rc::Rc<()>,
    f_reason: crate::public_types::S_10ff8b1f314d7166223db6f747cd094659e0a30cea06091fd91af4c5def686d8,
    f_state: crate::public_types::port_types_bff8ad47a5fd::T_SessionState,
    f_output: crate::public_types::port_types_bff8ad47a5fd::T_SessionWaitOutput,
}
#[derive(Clone)] pub struct T_SessionWaitValue(std::rc::Rc<std::cell::RefCell<D_SessionWaitValue>>);
impl T_SessionWaitValue {
    pub fn new(f_reason: crate::public_types::S_10ff8b1f314d7166223db6f747cd094659e0a30cea06091fd91af4c5def686d8, f_state: crate::public_types::port_types_bff8ad47a5fd::T_SessionState, f_output: crate::public_types::port_types_bff8ad47a5fd::T_SessionWaitOutput)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_SessionWaitValue{identity: std::rc::Rc::new(()), f_reason, f_state, f_output})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_reason(&self)->crate::public_types::S_10ff8b1f314d7166223db6f747cd094659e0a30cea06091fd91af4c5def686d8{self.0.borrow().f_reason.clone()}
    pub fn f_state(&self)->crate::public_types::port_types_bff8ad47a5fd::T_SessionState{self.0.borrow().f_state.clone()}
    pub fn f_output(&self)->crate::public_types::port_types_bff8ad47a5fd::T_SessionWaitOutput{self.0.borrow().f_output.clone()}
}

struct D_SessionWaitOutput {
    identity: std::rc::Rc<()>,
    f_records: super::ReadonlyArray<crate::public_types::port_types_bff8ad47a5fd::T_SessionHistoryRecord>,
    f_truncated: bool,
}
#[derive(Clone)] pub struct T_SessionWaitOutput(std::rc::Rc<std::cell::RefCell<D_SessionWaitOutput>>);
impl T_SessionWaitOutput {
    pub fn new(f_records: super::ReadonlyArray<crate::public_types::port_types_bff8ad47a5fd::T_SessionHistoryRecord>, f_truncated: bool)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_SessionWaitOutput{identity: std::rc::Rc::new(()), f_records, f_truncated})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_records(&self)->super::ReadonlyArray<crate::public_types::port_types_bff8ad47a5fd::T_SessionHistoryRecord>{self.0.borrow().f_records.clone()}
    pub fn f_truncated(&self)->bool{self.0.borrow().f_truncated.clone()}
}

pub type T_SessionHistoryRecord = crate::public_types::port_types_bff8ad47a5fd::T_SessionEventEntry;

struct D_SessionEventEntry {
    identity: std::rc::Rc<()>,
    f_type: crate::public_types::S_4a132c4321de4c3e6de08428779b3c857fde108406e6881c9250237e650647a3,
    f_event: crate::public_types::port_types_bff8ad47a5fd::T_SessionWireEvent,
}
#[derive(Clone)] pub struct T_SessionEventEntry(std::rc::Rc<std::cell::RefCell<D_SessionEventEntry>>);
impl T_SessionEventEntry {
    pub fn new(f_type: crate::public_types::S_4a132c4321de4c3e6de08428779b3c857fde108406e6881c9250237e650647a3, f_event: crate::public_types::port_types_bff8ad47a5fd::T_SessionWireEvent)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_SessionEventEntry{identity: std::rc::Rc::new(()), f_type, f_event})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_type(&self)->crate::public_types::S_4a132c4321de4c3e6de08428779b3c857fde108406e6881c9250237e650647a3{self.0.borrow().f_type.clone()}
    pub fn f_event(&self)->crate::public_types::port_types_bff8ad47a5fd::T_SessionWireEvent{self.0.borrow().f_event.clone()}
}

struct D_SessionWireEvent {
    identity: std::rc::Rc<()>,
    f_type: crate::wire::WireText,
    f_seq: f64,
    f_time: f64,
    f_data: crate::public_types::port_index_a7bd09005718::T_JsonValue,
    f_ignorable: super::MaybeMissing<crate::wire::LiteralBool<true>>,
    f_sourceEventSeqs: super::MaybeMissing<crate::public_types::port_index_a7bd09005718::T_JsonValue>,
    f_surfaceOp: super::MaybeMissing<crate::public_types::port_index_a7bd09005718::T_JsonValue>,
}
#[derive(Clone)] pub struct T_SessionWireEvent(std::rc::Rc<std::cell::RefCell<D_SessionWireEvent>>);
impl T_SessionWireEvent {
    pub fn new(f_type: crate::wire::WireText, f_seq: f64, f_time: f64, f_data: crate::public_types::port_index_a7bd09005718::T_JsonValue, f_ignorable: super::MaybeMissing<crate::wire::LiteralBool<true>>, f_sourceEventSeqs: super::MaybeMissing<crate::public_types::port_index_a7bd09005718::T_JsonValue>, f_surfaceOp: super::MaybeMissing<crate::public_types::port_index_a7bd09005718::T_JsonValue>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_SessionWireEvent{identity: std::rc::Rc::new(()), f_type, f_seq, f_time, f_data, f_ignorable, f_sourceEventSeqs, f_surfaceOp})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_type(&self)->crate::wire::WireText{self.0.borrow().f_type.clone()}
    pub fn f_seq(&self)->f64{self.0.borrow().f_seq.clone()}
    pub fn f_time(&self)->f64{self.0.borrow().f_time.clone()}
    pub fn f_data(&self)->crate::public_types::port_index_a7bd09005718::T_JsonValue{self.0.borrow().f_data.clone()}
    pub fn f_ignorable(&self)->super::MaybeMissing<crate::wire::LiteralBool<true>>{self.0.borrow().f_ignorable.clone()}
    pub fn f_sourceEventSeqs(&self)->super::MaybeMissing<crate::public_types::port_index_a7bd09005718::T_JsonValue>{self.0.borrow().f_sourceEventSeqs.clone()}
    pub fn f_surfaceOp(&self)->super::MaybeMissing<crate::public_types::port_index_a7bd09005718::T_JsonValue>{self.0.borrow().f_surfaceOp.clone()}
}


#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct B_N_ClientRuntimeResult_1 {
    identity: std::rc::Rc<()>,
    f_op: crate::public_types::S_5f68a7aca06b4bb6fb8a90ef642c46b393665306ee9cc6268563202fca27b68a,
    f_completion: crate::public_types::port_commands_7a1c002ba341::T_ClientRuntimeCompletion,
}
#[derive(Clone)] pub struct N_ClientRuntimeResult_1(std::rc::Rc<std::cell::RefCell<B_N_ClientRuntimeResult_1>>);
impl N_ClientRuntimeResult_1 {
    pub fn new(f_op: crate::public_types::S_5f68a7aca06b4bb6fb8a90ef642c46b393665306ee9cc6268563202fca27b68a, f_completion: crate::public_types::port_commands_7a1c002ba341::T_ClientRuntimeCompletion)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_ClientRuntimeResult_1{identity: std::rc::Rc::new(()), f_op, f_completion})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_op(&self)->crate::public_types::S_5f68a7aca06b4bb6fb8a90ef642c46b393665306ee9cc6268563202fca27b68a{self.0.borrow().f_op.clone()}
    pub fn f_completion(&self)->crate::public_types::port_commands_7a1c002ba341::T_ClientRuntimeCompletion{self.0.borrow().f_completion.clone()}
}

struct B_N_ClientRuntimeResult_2 {
    identity: std::rc::Rc<()>,
    f_op: crate::public_types::S_bf7a88ca3a8033eb04bee1a6a50ec16d1918022dea868871b4c1f6ff09da837b,
    f_properties: super::ReadonlyArray<crate::public_types::port_commands_7a1c002ba341::T_ClientRuntimePropertyDescriptor>,
    f_internalProperties: super::MaybeMissing<super::ReadonlyArray<crate::public_types::port_commands_7a1c002ba341::T_ClientRuntimeInternalPropertyDescriptor>>,
    f_exceptionDetails: super::MaybeMissing<crate::public_types::port_commands_7a1c002ba341::T_ClientRuntimeExceptionDetails>,
}
#[derive(Clone)] pub struct N_ClientRuntimeResult_2(std::rc::Rc<std::cell::RefCell<B_N_ClientRuntimeResult_2>>);
impl N_ClientRuntimeResult_2 {
    pub fn new(f_op: crate::public_types::S_bf7a88ca3a8033eb04bee1a6a50ec16d1918022dea868871b4c1f6ff09da837b, f_properties: super::ReadonlyArray<crate::public_types::port_commands_7a1c002ba341::T_ClientRuntimePropertyDescriptor>, f_internalProperties: super::MaybeMissing<super::ReadonlyArray<crate::public_types::port_commands_7a1c002ba341::T_ClientRuntimeInternalPropertyDescriptor>>, f_exceptionDetails: super::MaybeMissing<crate::public_types::port_commands_7a1c002ba341::T_ClientRuntimeExceptionDetails>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_ClientRuntimeResult_2{identity: std::rc::Rc::new(()), f_op, f_properties, f_internalProperties, f_exceptionDetails})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_op(&self)->crate::public_types::S_bf7a88ca3a8033eb04bee1a6a50ec16d1918022dea868871b4c1f6ff09da837b{self.0.borrow().f_op.clone()}
    pub fn f_properties(&self)->super::ReadonlyArray<crate::public_types::port_commands_7a1c002ba341::T_ClientRuntimePropertyDescriptor>{self.0.borrow().f_properties.clone()}
    pub fn f_internalProperties(&self)->super::MaybeMissing<super::ReadonlyArray<crate::public_types::port_commands_7a1c002ba341::T_ClientRuntimeInternalPropertyDescriptor>>{self.0.borrow().f_internalProperties.clone()}
    pub fn f_exceptionDetails(&self)->super::MaybeMissing<crate::public_types::port_commands_7a1c002ba341::T_ClientRuntimeExceptionDetails>{self.0.borrow().f_exceptionDetails.clone()}
}

struct B_N_ClientRuntimeResult_3 {
    identity: std::rc::Rc<()>,
    f_op: crate::public_types::S_05ecbee5e5f632b1049242669cf9cbd711d71c65d1fdfaca8a89794919293432,
    f_completion: crate::public_types::port_commands_7a1c002ba341::T_ClientRuntimeCompletion,
}
#[derive(Clone)] pub struct N_ClientRuntimeResult_3(std::rc::Rc<std::cell::RefCell<B_N_ClientRuntimeResult_3>>);
impl N_ClientRuntimeResult_3 {
    pub fn new(f_op: crate::public_types::S_05ecbee5e5f632b1049242669cf9cbd711d71c65d1fdfaca8a89794919293432, f_completion: crate::public_types::port_commands_7a1c002ba341::T_ClientRuntimeCompletion)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_ClientRuntimeResult_3{identity: std::rc::Rc::new(()), f_op, f_completion})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_op(&self)->crate::public_types::S_05ecbee5e5f632b1049242669cf9cbd711d71c65d1fdfaca8a89794919293432{self.0.borrow().f_op.clone()}
    pub fn f_completion(&self)->crate::public_types::port_commands_7a1c002ba341::T_ClientRuntimeCompletion{self.0.borrow().f_completion.clone()}
}

struct B_N_ClientRuntimeResult_4 {
    identity: std::rc::Rc<()>,
    f_op: crate::public_types::S_a126bb29d4747e3aa989488adf1f8278ab38bc3bdf222a4d516a543b953e9800,
    f_completion: crate::public_types::port_commands_7a1c002ba341::T_ClientRuntimeCompletion,
}
#[derive(Clone)] pub struct N_ClientRuntimeResult_4(std::rc::Rc<std::cell::RefCell<B_N_ClientRuntimeResult_4>>);
impl N_ClientRuntimeResult_4 {
    pub fn new(f_op: crate::public_types::S_a126bb29d4747e3aa989488adf1f8278ab38bc3bdf222a4d516a543b953e9800, f_completion: crate::public_types::port_commands_7a1c002ba341::T_ClientRuntimeCompletion)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_ClientRuntimeResult_4{identity: std::rc::Rc::new(()), f_op, f_completion})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_op(&self)->crate::public_types::S_a126bb29d4747e3aa989488adf1f8278ab38bc3bdf222a4d516a543b953e9800{self.0.borrow().f_op.clone()}
    pub fn f_completion(&self)->crate::public_types::port_commands_7a1c002ba341::T_ClientRuntimeCompletion{self.0.borrow().f_completion.clone()}
}

struct B_N_ClientRuntimeResult_5 {
    identity: std::rc::Rc<()>,
    f_op: crate::public_types::S_75557f7514abac4b3ce0ac00848cbe7c0b416e011759c78531c57e2d09d9dd72,
}
#[derive(Clone)] pub struct N_ClientRuntimeResult_5(std::rc::Rc<std::cell::RefCell<B_N_ClientRuntimeResult_5>>);
impl N_ClientRuntimeResult_5 {
    pub fn new(f_op: crate::public_types::S_75557f7514abac4b3ce0ac00848cbe7c0b416e011759c78531c57e2d09d9dd72)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_ClientRuntimeResult_5{identity: std::rc::Rc::new(()), f_op})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_op(&self)->crate::public_types::S_75557f7514abac4b3ce0ac00848cbe7c0b416e011759c78531c57e2d09d9dd72{self.0.borrow().f_op.clone()}
}
pub struct Z_N_ClientRuntimeResult_5 {
    f_op: crate::public_types::S_75557f7514abac4b3ce0ac00848cbe7c0b416e011759c78531c57e2d09d9dd72,
}
impl Z_N_ClientRuntimeResult_5 {
    pub fn new(f_op: crate::public_types::S_75557f7514abac4b3ce0ac00848cbe7c0b416e011759c78531c57e2d09d9dd72)->Self{Self{f_op}}
    pub fn f_op(&self)->&crate::public_types::S_75557f7514abac4b3ce0ac00848cbe7c0b416e011759c78531c57e2d09d9dd72{&self.f_op}
}

struct B_N_ClientRuntimeResult_6 {
    identity: std::rc::Rc<()>,
    f_op: crate::public_types::S_be210e74f67120027267abc475df0dfdec16aa5522078b9057df740f09ff395a,
}
#[derive(Clone)] pub struct N_ClientRuntimeResult_6(std::rc::Rc<std::cell::RefCell<B_N_ClientRuntimeResult_6>>);
impl N_ClientRuntimeResult_6 {
    pub fn new(f_op: crate::public_types::S_be210e74f67120027267abc475df0dfdec16aa5522078b9057df740f09ff395a)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_ClientRuntimeResult_6{identity: std::rc::Rc::new(()), f_op})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_op(&self)->crate::public_types::S_be210e74f67120027267abc475df0dfdec16aa5522078b9057df740f09ff395a{self.0.borrow().f_op.clone()}
}
pub struct Z_N_ClientRuntimeResult_6 {
    f_op: crate::public_types::S_be210e74f67120027267abc475df0dfdec16aa5522078b9057df740f09ff395a,
}
impl Z_N_ClientRuntimeResult_6 {
    pub fn new(f_op: crate::public_types::S_be210e74f67120027267abc475df0dfdec16aa5522078b9057df740f09ff395a)->Self{Self{f_op}}
    pub fn f_op(&self)->&crate::public_types::S_be210e74f67120027267abc475df0dfdec16aa5522078b9057df740f09ff395a{&self.f_op}
}

struct B_N_ClientRuntimeResult_7 {
    identity: std::rc::Rc<()>,
    f_op: crate::public_types::S_cd94b2db8a459d9376730428c827a9844d025bd5fe9716ae2da44c1a82d88420,
    f_names: super::ReadonlyArray<crate::wire::WireText>,
}
#[derive(Clone)] pub struct N_ClientRuntimeResult_7(std::rc::Rc<std::cell::RefCell<B_N_ClientRuntimeResult_7>>);
impl N_ClientRuntimeResult_7 {
    pub fn new(f_op: crate::public_types::S_cd94b2db8a459d9376730428c827a9844d025bd5fe9716ae2da44c1a82d88420, f_names: super::ReadonlyArray<crate::wire::WireText>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_ClientRuntimeResult_7{identity: std::rc::Rc::new(()), f_op, f_names})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_op(&self)->crate::public_types::S_cd94b2db8a459d9376730428c827a9844d025bd5fe9716ae2da44c1a82d88420{self.0.borrow().f_op.clone()}
    pub fn f_names(&self)->super::ReadonlyArray<crate::wire::WireText>{self.0.borrow().f_names.clone()}
}
pub struct Z_N_ClientRuntimeResult_7 {
    f_op: crate::public_types::S_cd94b2db8a459d9376730428c827a9844d025bd5fe9716ae2da44c1a82d88420,
    f_names: super::FrozenArray<crate::wire::WireText>,
}
impl Z_N_ClientRuntimeResult_7 {
    pub fn new(f_op: crate::public_types::S_cd94b2db8a459d9376730428c827a9844d025bd5fe9716ae2da44c1a82d88420, f_names: super::FrozenArray<crate::wire::WireText>)->Self{Self{f_op, f_names}}
    pub fn f_op(&self)->&crate::public_types::S_cd94b2db8a459d9376730428c827a9844d025bd5fe9716ae2da44c1a82d88420{&self.f_op}
    pub fn f_names(&self)->&super::FrozenArray<crate::wire::WireText>{&self.f_names}
}

#[derive(Clone)] pub enum U_ClientRuntimeResult_0 { V0(crate::public_types::port_commands_7a1c002ba341::N_ClientRuntimeResult_1), V1(crate::public_types::port_commands_7a1c002ba341::N_ClientRuntimeResult_2), V2(crate::public_types::port_commands_7a1c002ba341::N_ClientRuntimeResult_3), V3(crate::public_types::port_commands_7a1c002ba341::N_ClientRuntimeResult_4), V4(crate::public_types::port_commands_7a1c002ba341::N_ClientRuntimeResult_5), V5(crate::public_types::port_commands_7a1c002ba341::N_ClientRuntimeResult_6), V6(crate::public_types::port_commands_7a1c002ba341::N_ClientRuntimeResult_7) }

pub type T_ClientRuntimeResult = crate::public_types::port_commands_7a1c002ba341::U_ClientRuntimeResult_0;

pub type T_ClientRuntimeCompletion = crate::public_types::port_operations_e171ed3884d6::G_c326947c4103490c993e4b503cf644df2ea40f277939f6a38c0515a073a317ae;

pub type T_ClientRuntimePropertyDescriptor = crate::public_types::port_property_fee607f1b131::G_255d56a3bfb59f82dfcf77d8b691d4aa7c12a77f077fb6880edca2f67ebcb8f1;

pub type T_ClientRuntimeInternalPropertyDescriptor = crate::public_types::port_property_fee607f1b131::G_b376fa52b13703dc2cf487ed4805f2e9422d262c5dea020b380f8aa48ff6914e;

pub type T_ClientRuntimeExceptionDetails = crate::public_types::port_errors_4e5a8234812e::G_791f491ad8eb0e45377e877e6a30ae29f9cd2e5fb27b63630ba60861b67bc3b7;

struct D_ClientRuntimeError {
    identity: std::rc::Rc<()>,
    f_code: crate::public_types::S_d497b2098500af85f282ed66d7faa24f83eb1bd2e849b83372defbe08d09b74d,
    f_message: crate::wire::WireText,
}
#[derive(Clone)] pub struct T_ClientRuntimeError(std::rc::Rc<std::cell::RefCell<D_ClientRuntimeError>>);
impl T_ClientRuntimeError {
    pub fn new(f_code: crate::public_types::S_d497b2098500af85f282ed66d7faa24f83eb1bd2e849b83372defbe08d09b74d, f_message: crate::wire::WireText)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_ClientRuntimeError{identity: std::rc::Rc::new(()), f_code, f_message})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_code(&self)->crate::public_types::S_d497b2098500af85f282ed66d7faa24f83eb1bd2e849b83372defbe08d09b74d{self.0.borrow().f_code.clone()}
    pub fn f_message(&self)->crate::wire::WireText{self.0.borrow().f_message.clone()}
}
pub struct F_ClientRuntimeError {
    f_code: crate::public_types::S_d497b2098500af85f282ed66d7faa24f83eb1bd2e849b83372defbe08d09b74d,
    f_message: crate::wire::WireText,
}
impl F_ClientRuntimeError {
    pub fn new(f_code: crate::public_types::S_d497b2098500af85f282ed66d7faa24f83eb1bd2e849b83372defbe08d09b74d, f_message: crate::wire::WireText)->Self{Self{f_code, f_message}}
    pub fn f_code(&self)->&crate::public_types::S_d497b2098500af85f282ed66d7faa24f83eb1bd2e849b83372defbe08d09b74d{&self.f_code}
    pub fn f_message(&self)->&crate::wire::WireText{&self.f_message}
}

#[derive(Clone)] pub enum U_ClientRuntimeCommand_0 { V0(crate::public_types::port_commands_7a1c002ba341::T_ClientRuntimeEvaluateCommand), V1(crate::public_types::port_commands_7a1c002ba341::T_ClientRuntimeGetPropertiesCommand), V2(crate::public_types::port_commands_7a1c002ba341::T_ClientRuntimeCallFunctionCommand), V3(crate::public_types::port_commands_7a1c002ba341::T_ClientRuntimeAwaitPromiseCommand), V4(crate::public_types::port_commands_7a1c002ba341::T_ClientRuntimeReleaseObjectCommand), V5(crate::public_types::port_commands_7a1c002ba341::T_ClientRuntimeReleaseObjectGroupCommand), V6(crate::public_types::port_commands_7a1c002ba341::T_ClientRuntimeGlobalLexicalScopeNamesCommand) }

pub type T_ClientRuntimeCommand = crate::public_types::port_commands_7a1c002ba341::U_ClientRuntimeCommand_0;

struct D_ClientRuntimeEvaluateCommand {
    identity: std::rc::Rc<()>,
    f_expression: crate::wire::WireText,
    f_context: super::MaybeMissing<crate::public_types::port_operations_e171ed3884d6::T_RuntimeExecutionContext>,
    f_objectGroup: super::MaybeMissing<crate::wire::WireText>,
    f_includeCommandLineAPI: super::MaybeMissing<bool>,
    f_silent: super::MaybeMissing<bool>,
    f_returnByValue: super::MaybeMissing<bool>,
    f_generatePreview: super::MaybeMissing<bool>,
    f_userGesture: super::MaybeMissing<bool>,
    f_awaitPromise: super::MaybeMissing<bool>,
    f_disableBreaks: super::MaybeMissing<bool>,
    f_replMode: super::MaybeMissing<bool>,
    f_allowUnsafeEvalBlockedByCSP: super::MaybeMissing<bool>,
    f_throwOnSideEffect: super::MaybeMissing<bool>,
    f_serializationOptions: super::MaybeMissing<crate::public_types::port_json_09a4a81a199a::T_InspectorJsonObject>,
    f_timeoutMs: super::MaybeMissing<f64>,
    f_op: crate::public_types::S_5f68a7aca06b4bb6fb8a90ef642c46b393665306ee9cc6268563202fca27b68a,
}
#[derive(Clone)] pub struct T_ClientRuntimeEvaluateCommand(std::rc::Rc<std::cell::RefCell<D_ClientRuntimeEvaluateCommand>>);
impl T_ClientRuntimeEvaluateCommand {
    pub fn new(f_expression: crate::wire::WireText, f_context: super::MaybeMissing<crate::public_types::port_operations_e171ed3884d6::T_RuntimeExecutionContext>, f_objectGroup: super::MaybeMissing<crate::wire::WireText>, f_includeCommandLineAPI: super::MaybeMissing<bool>, f_silent: super::MaybeMissing<bool>, f_returnByValue: super::MaybeMissing<bool>, f_generatePreview: super::MaybeMissing<bool>, f_userGesture: super::MaybeMissing<bool>, f_awaitPromise: super::MaybeMissing<bool>, f_disableBreaks: super::MaybeMissing<bool>, f_replMode: super::MaybeMissing<bool>, f_allowUnsafeEvalBlockedByCSP: super::MaybeMissing<bool>, f_throwOnSideEffect: super::MaybeMissing<bool>, f_serializationOptions: super::MaybeMissing<crate::public_types::port_json_09a4a81a199a::T_InspectorJsonObject>, f_timeoutMs: super::MaybeMissing<f64>, f_op: crate::public_types::S_5f68a7aca06b4bb6fb8a90ef642c46b393665306ee9cc6268563202fca27b68a)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_ClientRuntimeEvaluateCommand{identity: std::rc::Rc::new(()), f_expression, f_context, f_objectGroup, f_includeCommandLineAPI, f_silent, f_returnByValue, f_generatePreview, f_userGesture, f_awaitPromise, f_disableBreaks, f_replMode, f_allowUnsafeEvalBlockedByCSP, f_throwOnSideEffect, f_serializationOptions, f_timeoutMs, f_op})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_expression(&self)->crate::wire::WireText{self.0.borrow().f_expression.clone()}
    pub fn f_context(&self)->super::MaybeMissing<crate::public_types::port_operations_e171ed3884d6::T_RuntimeExecutionContext>{self.0.borrow().f_context.clone()}
    pub fn f_objectGroup(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_objectGroup.clone()}
    pub fn f_includeCommandLineAPI(&self)->super::MaybeMissing<bool>{self.0.borrow().f_includeCommandLineAPI.clone()}
    pub fn f_silent(&self)->super::MaybeMissing<bool>{self.0.borrow().f_silent.clone()}
    pub fn f_returnByValue(&self)->super::MaybeMissing<bool>{self.0.borrow().f_returnByValue.clone()}
    pub fn f_generatePreview(&self)->super::MaybeMissing<bool>{self.0.borrow().f_generatePreview.clone()}
    pub fn f_userGesture(&self)->super::MaybeMissing<bool>{self.0.borrow().f_userGesture.clone()}
    pub fn f_awaitPromise(&self)->super::MaybeMissing<bool>{self.0.borrow().f_awaitPromise.clone()}
    pub fn f_disableBreaks(&self)->super::MaybeMissing<bool>{self.0.borrow().f_disableBreaks.clone()}
    pub fn f_replMode(&self)->super::MaybeMissing<bool>{self.0.borrow().f_replMode.clone()}
    pub fn f_allowUnsafeEvalBlockedByCSP(&self)->super::MaybeMissing<bool>{self.0.borrow().f_allowUnsafeEvalBlockedByCSP.clone()}
    pub fn f_throwOnSideEffect(&self)->super::MaybeMissing<bool>{self.0.borrow().f_throwOnSideEffect.clone()}
    pub fn f_serializationOptions(&self)->super::MaybeMissing<crate::public_types::port_json_09a4a81a199a::T_InspectorJsonObject>{self.0.borrow().f_serializationOptions.clone()}
    pub fn f_timeoutMs(&self)->super::MaybeMissing<f64>{self.0.borrow().f_timeoutMs.clone()}
    pub fn f_op(&self)->crate::public_types::S_5f68a7aca06b4bb6fb8a90ef642c46b393665306ee9cc6268563202fca27b68a{self.0.borrow().f_op.clone()}
}

struct D_ClientRuntimeGetPropertiesCommand {
    base: crate::public_types::port_operations_e171ed3884d6::G_52dfb7da236a6dbab12b0d84c9135de89c81494fbbc05d6b829bdb75855aef21,
    f_op: crate::public_types::S_bf7a88ca3a8033eb04bee1a6a50ec16d1918022dea868871b4c1f6ff09da837b,
}
#[derive(Clone)] pub struct T_ClientRuntimeGetPropertiesCommand(std::rc::Rc<std::cell::RefCell<D_ClientRuntimeGetPropertiesCommand>>);
impl T_ClientRuntimeGetPropertiesCommand {
    pub fn new(f_handle: crate::public_types::port_ids_ad921bc4de48::T_ClientRemoteObjectHandle, f_ownProperties: super::MaybeMissing<bool>, f_accessorPropertiesOnly: super::MaybeMissing<bool>, f_generatePreview: super::MaybeMissing<bool>, f_nonIndexedPropertiesOnly: super::MaybeMissing<bool>, f_op: crate::public_types::S_bf7a88ca3a8033eb04bee1a6a50ec16d1918022dea868871b4c1f6ff09da837b)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_ClientRuntimeGetPropertiesCommand{base: <crate::public_types::port_operations_e171ed3884d6::G_52dfb7da236a6dbab12b0d84c9135de89c81494fbbc05d6b829bdb75855aef21>::new(f_handle, f_ownProperties, f_accessorPropertiesOnly, f_generatePreview, f_nonIndexedPropertiesOnly), f_op})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}
    pub fn as_base(&self)->crate::public_types::port_operations_e171ed3884d6::G_52dfb7da236a6dbab12b0d84c9135de89c81494fbbc05d6b829bdb75855aef21 { self.0.borrow().base.clone() }
    pub fn object_identity(&self)->std::rc::Rc<()> { self.as_base().object_identity() }
    pub fn f_handle(&self)->crate::public_types::port_ids_ad921bc4de48::T_ClientRemoteObjectHandle{self.as_base().f_handle()}
    pub fn f_ownProperties(&self)->super::MaybeMissing<bool>{self.as_base().f_ownProperties()}
    pub fn f_accessorPropertiesOnly(&self)->super::MaybeMissing<bool>{self.as_base().f_accessorPropertiesOnly()}
    pub fn f_generatePreview(&self)->super::MaybeMissing<bool>{self.as_base().f_generatePreview()}
    pub fn f_nonIndexedPropertiesOnly(&self)->super::MaybeMissing<bool>{self.as_base().f_nonIndexedPropertiesOnly()}
    pub fn f_op(&self)->crate::public_types::S_bf7a88ca3a8033eb04bee1a6a50ec16d1918022dea868871b4c1f6ff09da837b{self.0.borrow().f_op.clone()}
}
pub struct F_ClientRuntimeGetPropertiesCommand {
    f_handle: crate::public_types::port_ids_ad921bc4de48::T_ClientRemoteObjectHandle,
    f_ownProperties: super::MaybeMissing<bool>,
    f_accessorPropertiesOnly: super::MaybeMissing<bool>,
    f_generatePreview: super::MaybeMissing<bool>,
    f_nonIndexedPropertiesOnly: super::MaybeMissing<bool>,
    f_op: crate::public_types::S_bf7a88ca3a8033eb04bee1a6a50ec16d1918022dea868871b4c1f6ff09da837b,
}
impl F_ClientRuntimeGetPropertiesCommand {
    pub fn new(f_handle: crate::public_types::port_ids_ad921bc4de48::T_ClientRemoteObjectHandle, f_ownProperties: super::MaybeMissing<bool>, f_accessorPropertiesOnly: super::MaybeMissing<bool>, f_generatePreview: super::MaybeMissing<bool>, f_nonIndexedPropertiesOnly: super::MaybeMissing<bool>, f_op: crate::public_types::S_bf7a88ca3a8033eb04bee1a6a50ec16d1918022dea868871b4c1f6ff09da837b)->Self{Self{f_handle, f_ownProperties, f_accessorPropertiesOnly, f_generatePreview, f_nonIndexedPropertiesOnly, f_op}}
    pub fn f_handle(&self)->&crate::public_types::port_ids_ad921bc4de48::T_ClientRemoteObjectHandle{&self.f_handle}
    pub fn f_ownProperties(&self)->&super::MaybeMissing<bool>{&self.f_ownProperties}
    pub fn f_accessorPropertiesOnly(&self)->&super::MaybeMissing<bool>{&self.f_accessorPropertiesOnly}
    pub fn f_generatePreview(&self)->&super::MaybeMissing<bool>{&self.f_generatePreview}
    pub fn f_nonIndexedPropertiesOnly(&self)->&super::MaybeMissing<bool>{&self.f_nonIndexedPropertiesOnly}
    pub fn f_op(&self)->&crate::public_types::S_bf7a88ca3a8033eb04bee1a6a50ec16d1918022dea868871b4c1f6ff09da837b{&self.f_op}
}

struct D_ClientRuntimeCallFunctionCommand {
    base: crate::public_types::port_operations_e171ed3884d6::G_121ef1706e76cd017493d25066f910138ae97ab1c7ce6f34a6d33094c565641d,
    f_op: crate::public_types::S_05ecbee5e5f632b1049242669cf9cbd711d71c65d1fdfaca8a89794919293432,
}
#[derive(Clone)] pub struct T_ClientRuntimeCallFunctionCommand(std::rc::Rc<std::cell::RefCell<D_ClientRuntimeCallFunctionCommand>>);
impl T_ClientRuntimeCallFunctionCommand {
    pub fn new(f_functionDeclaration: crate::wire::WireText, f_context: super::MaybeMissing<crate::public_types::port_operations_e171ed3884d6::T_RuntimeExecutionContext>, f_receiver: super::MaybeMissing<crate::public_types::port_ids_ad921bc4de48::T_ClientRemoteObjectHandle>, f_arguments: super::MaybeMissing<super::ReadonlyArray<crate::public_types::port_operations_e171ed3884d6::T_RuntimeCallArgument<crate::public_types::port_ids_ad921bc4de48::T_ClientRemoteObjectHandle>>>, f_objectGroup: super::MaybeMissing<crate::wire::WireText>, f_silent: super::MaybeMissing<bool>, f_returnByValue: super::MaybeMissing<bool>, f_generatePreview: super::MaybeMissing<bool>, f_userGesture: super::MaybeMissing<bool>, f_awaitPromise: super::MaybeMissing<bool>, f_throwOnSideEffect: super::MaybeMissing<bool>, f_serializationOptions: super::MaybeMissing<crate::public_types::port_json_09a4a81a199a::T_InspectorJsonObject>, f_op: crate::public_types::S_05ecbee5e5f632b1049242669cf9cbd711d71c65d1fdfaca8a89794919293432)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_ClientRuntimeCallFunctionCommand{base: <crate::public_types::port_operations_e171ed3884d6::G_121ef1706e76cd017493d25066f910138ae97ab1c7ce6f34a6d33094c565641d>::new(f_functionDeclaration, f_context, f_receiver, f_arguments, f_objectGroup, f_silent, f_returnByValue, f_generatePreview, f_userGesture, f_awaitPromise, f_throwOnSideEffect, f_serializationOptions), f_op})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}
    pub fn as_base(&self)->crate::public_types::port_operations_e171ed3884d6::G_121ef1706e76cd017493d25066f910138ae97ab1c7ce6f34a6d33094c565641d { self.0.borrow().base.clone() }
    pub fn object_identity(&self)->std::rc::Rc<()> { self.as_base().object_identity() }
    pub fn f_functionDeclaration(&self)->crate::wire::WireText{self.as_base().f_functionDeclaration()}
    pub fn f_context(&self)->super::MaybeMissing<crate::public_types::port_operations_e171ed3884d6::T_RuntimeExecutionContext>{self.as_base().f_context()}
    pub fn f_receiver(&self)->super::MaybeMissing<crate::public_types::port_ids_ad921bc4de48::T_ClientRemoteObjectHandle>{self.as_base().f_receiver()}
    pub fn f_arguments(&self)->super::MaybeMissing<super::ReadonlyArray<crate::public_types::port_operations_e171ed3884d6::T_RuntimeCallArgument<crate::public_types::port_ids_ad921bc4de48::T_ClientRemoteObjectHandle>>>{self.as_base().f_arguments()}
    pub fn f_objectGroup(&self)->super::MaybeMissing<crate::wire::WireText>{self.as_base().f_objectGroup()}
    pub fn f_silent(&self)->super::MaybeMissing<bool>{self.as_base().f_silent()}
    pub fn f_returnByValue(&self)->super::MaybeMissing<bool>{self.as_base().f_returnByValue()}
    pub fn f_generatePreview(&self)->super::MaybeMissing<bool>{self.as_base().f_generatePreview()}
    pub fn f_userGesture(&self)->super::MaybeMissing<bool>{self.as_base().f_userGesture()}
    pub fn f_awaitPromise(&self)->super::MaybeMissing<bool>{self.as_base().f_awaitPromise()}
    pub fn f_throwOnSideEffect(&self)->super::MaybeMissing<bool>{self.as_base().f_throwOnSideEffect()}
    pub fn f_serializationOptions(&self)->super::MaybeMissing<crate::public_types::port_json_09a4a81a199a::T_InspectorJsonObject>{self.as_base().f_serializationOptions()}
    pub fn f_op(&self)->crate::public_types::S_05ecbee5e5f632b1049242669cf9cbd711d71c65d1fdfaca8a89794919293432{self.0.borrow().f_op.clone()}
}

struct D_ClientRuntimeAwaitPromiseCommand {
    base: crate::public_types::port_operations_e171ed3884d6::G_f8d7528fc5e44c04640edadf24702d519c69261b3ece4757a5dc93f40317f73a,
    f_op: crate::public_types::S_a126bb29d4747e3aa989488adf1f8278ab38bc3bdf222a4d516a543b953e9800,
}
#[derive(Clone)] pub struct T_ClientRuntimeAwaitPromiseCommand(std::rc::Rc<std::cell::RefCell<D_ClientRuntimeAwaitPromiseCommand>>);
impl T_ClientRuntimeAwaitPromiseCommand {
    pub fn new(f_promise: crate::public_types::port_ids_ad921bc4de48::T_ClientRemoteObjectHandle, f_returnByValue: super::MaybeMissing<bool>, f_generatePreview: super::MaybeMissing<bool>, f_op: crate::public_types::S_a126bb29d4747e3aa989488adf1f8278ab38bc3bdf222a4d516a543b953e9800)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_ClientRuntimeAwaitPromiseCommand{base: <crate::public_types::port_operations_e171ed3884d6::G_f8d7528fc5e44c04640edadf24702d519c69261b3ece4757a5dc93f40317f73a>::new(f_promise, f_returnByValue, f_generatePreview), f_op})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}
    pub fn as_base(&self)->crate::public_types::port_operations_e171ed3884d6::G_f8d7528fc5e44c04640edadf24702d519c69261b3ece4757a5dc93f40317f73a { self.0.borrow().base.clone() }
    pub fn object_identity(&self)->std::rc::Rc<()> { self.as_base().object_identity() }
    pub fn f_promise(&self)->crate::public_types::port_ids_ad921bc4de48::T_ClientRemoteObjectHandle{self.as_base().f_promise()}
    pub fn f_returnByValue(&self)->super::MaybeMissing<bool>{self.as_base().f_returnByValue()}
    pub fn f_generatePreview(&self)->super::MaybeMissing<bool>{self.as_base().f_generatePreview()}
    pub fn f_op(&self)->crate::public_types::S_a126bb29d4747e3aa989488adf1f8278ab38bc3bdf222a4d516a543b953e9800{self.0.borrow().f_op.clone()}
}
pub struct F_ClientRuntimeAwaitPromiseCommand {
    f_promise: crate::public_types::port_ids_ad921bc4de48::T_ClientRemoteObjectHandle,
    f_returnByValue: super::MaybeMissing<bool>,
    f_generatePreview: super::MaybeMissing<bool>,
    f_op: crate::public_types::S_a126bb29d4747e3aa989488adf1f8278ab38bc3bdf222a4d516a543b953e9800,
}
impl F_ClientRuntimeAwaitPromiseCommand {
    pub fn new(f_promise: crate::public_types::port_ids_ad921bc4de48::T_ClientRemoteObjectHandle, f_returnByValue: super::MaybeMissing<bool>, f_generatePreview: super::MaybeMissing<bool>, f_op: crate::public_types::S_a126bb29d4747e3aa989488adf1f8278ab38bc3bdf222a4d516a543b953e9800)->Self{Self{f_promise, f_returnByValue, f_generatePreview, f_op}}
    pub fn f_promise(&self)->&crate::public_types::port_ids_ad921bc4de48::T_ClientRemoteObjectHandle{&self.f_promise}
    pub fn f_returnByValue(&self)->&super::MaybeMissing<bool>{&self.f_returnByValue}
    pub fn f_generatePreview(&self)->&super::MaybeMissing<bool>{&self.f_generatePreview}
    pub fn f_op(&self)->&crate::public_types::S_a126bb29d4747e3aa989488adf1f8278ab38bc3bdf222a4d516a543b953e9800{&self.f_op}
}

struct D_ClientRuntimeReleaseObjectCommand {
    identity: std::rc::Rc<()>,
    f_op: crate::public_types::S_75557f7514abac4b3ce0ac00848cbe7c0b416e011759c78531c57e2d09d9dd72,
    f_handle: crate::public_types::port_ids_ad921bc4de48::T_ClientRemoteObjectHandle,
}
#[derive(Clone)] pub struct T_ClientRuntimeReleaseObjectCommand(std::rc::Rc<std::cell::RefCell<D_ClientRuntimeReleaseObjectCommand>>);
impl T_ClientRuntimeReleaseObjectCommand {
    pub fn new(f_op: crate::public_types::S_75557f7514abac4b3ce0ac00848cbe7c0b416e011759c78531c57e2d09d9dd72, f_handle: crate::public_types::port_ids_ad921bc4de48::T_ClientRemoteObjectHandle)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_ClientRuntimeReleaseObjectCommand{identity: std::rc::Rc::new(()), f_op, f_handle})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_op(&self)->crate::public_types::S_75557f7514abac4b3ce0ac00848cbe7c0b416e011759c78531c57e2d09d9dd72{self.0.borrow().f_op.clone()}
    pub fn f_handle(&self)->crate::public_types::port_ids_ad921bc4de48::T_ClientRemoteObjectHandle{self.0.borrow().f_handle.clone()}
}
pub struct F_ClientRuntimeReleaseObjectCommand {
    f_op: crate::public_types::S_75557f7514abac4b3ce0ac00848cbe7c0b416e011759c78531c57e2d09d9dd72,
    f_handle: crate::public_types::port_ids_ad921bc4de48::T_ClientRemoteObjectHandle,
}
impl F_ClientRuntimeReleaseObjectCommand {
    pub fn new(f_op: crate::public_types::S_75557f7514abac4b3ce0ac00848cbe7c0b416e011759c78531c57e2d09d9dd72, f_handle: crate::public_types::port_ids_ad921bc4de48::T_ClientRemoteObjectHandle)->Self{Self{f_op, f_handle}}
    pub fn f_op(&self)->&crate::public_types::S_75557f7514abac4b3ce0ac00848cbe7c0b416e011759c78531c57e2d09d9dd72{&self.f_op}
    pub fn f_handle(&self)->&crate::public_types::port_ids_ad921bc4de48::T_ClientRemoteObjectHandle{&self.f_handle}
}

struct D_ClientRuntimeReleaseObjectGroupCommand {
    identity: std::rc::Rc<()>,
    f_op: crate::public_types::S_be210e74f67120027267abc475df0dfdec16aa5522078b9057df740f09ff395a,
    f_objectGroup: crate::wire::WireText,
}
#[derive(Clone)] pub struct T_ClientRuntimeReleaseObjectGroupCommand(std::rc::Rc<std::cell::RefCell<D_ClientRuntimeReleaseObjectGroupCommand>>);
impl T_ClientRuntimeReleaseObjectGroupCommand {
    pub fn new(f_op: crate::public_types::S_be210e74f67120027267abc475df0dfdec16aa5522078b9057df740f09ff395a, f_objectGroup: crate::wire::WireText)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_ClientRuntimeReleaseObjectGroupCommand{identity: std::rc::Rc::new(()), f_op, f_objectGroup})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_op(&self)->crate::public_types::S_be210e74f67120027267abc475df0dfdec16aa5522078b9057df740f09ff395a{self.0.borrow().f_op.clone()}
    pub fn f_objectGroup(&self)->crate::wire::WireText{self.0.borrow().f_objectGroup.clone()}
}
pub struct F_ClientRuntimeReleaseObjectGroupCommand {
    f_op: crate::public_types::S_be210e74f67120027267abc475df0dfdec16aa5522078b9057df740f09ff395a,
    f_objectGroup: crate::wire::WireText,
}
impl F_ClientRuntimeReleaseObjectGroupCommand {
    pub fn new(f_op: crate::public_types::S_be210e74f67120027267abc475df0dfdec16aa5522078b9057df740f09ff395a, f_objectGroup: crate::wire::WireText)->Self{Self{f_op, f_objectGroup}}
    pub fn f_op(&self)->&crate::public_types::S_be210e74f67120027267abc475df0dfdec16aa5522078b9057df740f09ff395a{&self.f_op}
    pub fn f_objectGroup(&self)->&crate::wire::WireText{&self.f_objectGroup}
}

struct D_ClientRuntimeGlobalLexicalScopeNamesCommand {
    identity: std::rc::Rc<()>,
    f_op: crate::public_types::S_cd94b2db8a459d9376730428c827a9844d025bd5fe9716ae2da44c1a82d88420,
}
#[derive(Clone)] pub struct T_ClientRuntimeGlobalLexicalScopeNamesCommand(std::rc::Rc<std::cell::RefCell<D_ClientRuntimeGlobalLexicalScopeNamesCommand>>);
impl T_ClientRuntimeGlobalLexicalScopeNamesCommand {
    pub fn new(f_op: crate::public_types::S_cd94b2db8a459d9376730428c827a9844d025bd5fe9716ae2da44c1a82d88420)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_ClientRuntimeGlobalLexicalScopeNamesCommand{identity: std::rc::Rc::new(()), f_op})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_op(&self)->crate::public_types::S_cd94b2db8a459d9376730428c827a9844d025bd5fe9716ae2da44c1a82d88420{self.0.borrow().f_op.clone()}
}
pub struct F_ClientRuntimeGlobalLexicalScopeNamesCommand {
    f_op: crate::public_types::S_cd94b2db8a459d9376730428c827a9844d025bd5fe9716ae2da44c1a82d88420,
}
impl F_ClientRuntimeGlobalLexicalScopeNamesCommand {
    pub fn new(f_op: crate::public_types::S_cd94b2db8a459d9376730428c827a9844d025bd5fe9716ae2da44c1a82d88420)->Self{Self{f_op}}
    pub fn f_op(&self)->&crate::public_types::S_cd94b2db8a459d9376730428c827a9844d025bd5fe9716ae2da44c1a82d88420{&self.f_op}
}

pub type T_ClientRuntimeRemoteObject = crate::public_types::port_remote_object_5310cce89f91::G_cededcd373eb06db633620552faa0e8152d0ed2b865728486264ef63c0fea9e7;

pub type T_ClientCallArgument = crate::public_types::port_operations_e171ed3884d6::G_4858eae4a4fdc1ae515d963268516baacb663d7ab03d35298fb1055e9c1c1b53;


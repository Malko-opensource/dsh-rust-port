#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_ConnectorOperation<P_0: super::StringValue, P_1: super::StringValue> {
    identity: std::rc::Rc<()>,
    f_id: crate::brands::port_types_822f756e8f6c::T_ConnectorOperationId,
    f_kind: P_0,
    f_phase: P_1,
    f_cancellable: bool,
    f_authorizationUrl: super::MaybeMissing<crate::wire::WireText>,
}
#[derive(Clone)] pub struct T_ConnectorOperation<P_0: super::StringValue, P_1: super::StringValue>(std::rc::Rc<std::cell::RefCell<D_ConnectorOperation<P_0, P_1>>>);
impl<P_0: super::StringValue, P_1: super::StringValue> T_ConnectorOperation<P_0, P_1> {
    pub fn new(f_id: crate::brands::port_types_822f756e8f6c::T_ConnectorOperationId, f_kind: P_0, f_phase: P_1, f_cancellable: bool, f_authorizationUrl: super::MaybeMissing<crate::wire::WireText>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_ConnectorOperation{identity: std::rc::Rc::new(()), f_id, f_kind, f_phase, f_cancellable, f_authorizationUrl})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_id(&self)->crate::brands::port_types_822f756e8f6c::T_ConnectorOperationId{self.0.borrow().f_id.clone()}
    pub fn f_kind(&self)->P_0{self.0.borrow().f_kind.clone()}
    pub fn f_phase(&self)->P_1{self.0.borrow().f_phase.clone()}
    pub fn f_cancellable(&self)->bool{self.0.borrow().f_cancellable.clone()}
    pub fn f_authorizationUrl(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_authorizationUrl.clone()}
}
pub struct F_ConnectorOperation<P_0: super::StringValue, P_1: super::StringValue> {
    f_id: crate::brands::port_types_822f756e8f6c::T_ConnectorOperationId,
    f_kind: P_0,
    f_phase: P_1,
    f_cancellable: bool,
    f_authorizationUrl: super::MaybeMissing<crate::wire::WireText>,
}
impl<P_0: super::StringValue, P_1: super::StringValue> F_ConnectorOperation<P_0, P_1> {
    pub fn new(f_id: crate::brands::port_types_822f756e8f6c::T_ConnectorOperationId, f_kind: P_0, f_phase: P_1, f_cancellable: bool, f_authorizationUrl: super::MaybeMissing<crate::wire::WireText>)->Self{Self{f_id, f_kind, f_phase, f_cancellable, f_authorizationUrl}}
    pub fn f_id(&self)->&crate::brands::port_types_822f756e8f6c::T_ConnectorOperationId{&self.f_id}
    pub fn f_kind(&self)->&P_0{&self.f_kind}
    pub fn f_phase(&self)->&P_1{&self.f_phase}
    pub fn f_cancellable(&self)->&bool{&self.f_cancellable}
    pub fn f_authorizationUrl(&self)->&super::MaybeMissing<crate::wire::WireText>{&self.f_authorizationUrl}
}

pub type T_AnyConnectorAccountView = crate::public_types::port_types_822f756e8f6c::G_d08eeafe70df91b91f02426c9a75e3384ce6f38f92b786e90c540caa7ee826c0;

struct B_G_d08eeafe70df91b91f02426c9a75e3384ce6f38f92b786e90c540caa7ee826c0 {
    identity: std::rc::Rc<()>,
    f_account: super::Unknown,
    f_operation: super::MaybeMissing<crate::public_types::port_types_822f756e8f6c::G_707390ad9bf6479fdab519af2e9088022692d7664ba9794dfb08983b9850e214>,
    f_result: super::MaybeMissing<crate::public_types::port_types_822f756e8f6c::G_548d5a147d0e3f3d34972bf38780ef62f9f4a6bb5cd75c1306e48cb9e15ff365>,
}
#[derive(Clone)] pub struct G_d08eeafe70df91b91f02426c9a75e3384ce6f38f92b786e90c540caa7ee826c0(std::rc::Rc<std::cell::RefCell<B_G_d08eeafe70df91b91f02426c9a75e3384ce6f38f92b786e90c540caa7ee826c0>>);
impl G_d08eeafe70df91b91f02426c9a75e3384ce6f38f92b786e90c540caa7ee826c0 {
    pub fn new(f_account: super::Unknown, f_operation: super::MaybeMissing<crate::public_types::port_types_822f756e8f6c::G_707390ad9bf6479fdab519af2e9088022692d7664ba9794dfb08983b9850e214>, f_result: super::MaybeMissing<crate::public_types::port_types_822f756e8f6c::G_548d5a147d0e3f3d34972bf38780ef62f9f4a6bb5cd75c1306e48cb9e15ff365>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_G_d08eeafe70df91b91f02426c9a75e3384ce6f38f92b786e90c540caa7ee826c0{identity: std::rc::Rc::new(()), f_account, f_operation, f_result})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_account(&self)->super::Unknown{self.0.borrow().f_account.clone()}
    pub fn f_operation(&self)->super::MaybeMissing<crate::public_types::port_types_822f756e8f6c::G_707390ad9bf6479fdab519af2e9088022692d7664ba9794dfb08983b9850e214>{self.0.borrow().f_operation.clone()}
    pub fn f_result(&self)->super::MaybeMissing<crate::public_types::port_types_822f756e8f6c::G_548d5a147d0e3f3d34972bf38780ef62f9f4a6bb5cd75c1306e48cb9e15ff365>{self.0.borrow().f_result.clone()}
}

pub type G_707390ad9bf6479fdab519af2e9088022692d7664ba9794dfb08983b9850e214 = crate::public_types::port_types_822f756e8f6c::T_ConnectorOperation<crate::wire::WireText, crate::wire::WireText>;

struct B_G_548d5a147d0e3f3d34972bf38780ef62f9f4a6bb5cd75c1306e48cb9e15ff365 {
    identity: std::rc::Rc<()>,
    f_id: crate::brands::port_types_822f756e8f6c::T_ConnectorOperationId,
    f_kind: crate::wire::WireText,
    f_outcome: crate::public_types::S_6550aabe3786593ffbb1766f49ec5d85da7d021fcff54363b445507b24e5f38c,
    f_failure: super::MaybeMissing<super::Unknown>,
}
#[derive(Clone)] pub struct G_548d5a147d0e3f3d34972bf38780ef62f9f4a6bb5cd75c1306e48cb9e15ff365(std::rc::Rc<std::cell::RefCell<B_G_548d5a147d0e3f3d34972bf38780ef62f9f4a6bb5cd75c1306e48cb9e15ff365>>);
impl G_548d5a147d0e3f3d34972bf38780ef62f9f4a6bb5cd75c1306e48cb9e15ff365 {
    pub fn new(f_id: crate::brands::port_types_822f756e8f6c::T_ConnectorOperationId, f_kind: crate::wire::WireText, f_outcome: crate::public_types::S_6550aabe3786593ffbb1766f49ec5d85da7d021fcff54363b445507b24e5f38c, f_failure: super::MaybeMissing<super::Unknown>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_G_548d5a147d0e3f3d34972bf38780ef62f9f4a6bb5cd75c1306e48cb9e15ff365{identity: std::rc::Rc::new(()), f_id, f_kind, f_outcome, f_failure})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_id(&self)->crate::brands::port_types_822f756e8f6c::T_ConnectorOperationId{self.0.borrow().f_id.clone()}
    pub fn f_kind(&self)->crate::wire::WireText{self.0.borrow().f_kind.clone()}
    pub fn f_outcome(&self)->crate::public_types::S_6550aabe3786593ffbb1766f49ec5d85da7d021fcff54363b445507b24e5f38c{self.0.borrow().f_outcome.clone()}
    pub fn f_failure(&self)->super::MaybeMissing<super::Unknown>{self.0.borrow().f_failure.clone()}
}

struct D_ConnectorAccountConfirmation {
    identity: std::rc::Rc<()>,
    f_title: crate::public_types::port_types_7f323fe93dec::T_LocalizedText,
    f_body: crate::public_types::port_types_7f323fe93dec::T_LocalizedText,
    f_label: crate::public_types::port_types_7f323fe93dec::T_LocalizedText,
}
#[derive(Clone)] pub struct T_ConnectorAccountConfirmation(std::rc::Rc<std::cell::RefCell<D_ConnectorAccountConfirmation>>);
impl T_ConnectorAccountConfirmation {
    pub fn new(f_title: crate::public_types::port_types_7f323fe93dec::T_LocalizedText, f_body: crate::public_types::port_types_7f323fe93dec::T_LocalizedText, f_label: crate::public_types::port_types_7f323fe93dec::T_LocalizedText)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_ConnectorAccountConfirmation{identity: std::rc::Rc::new(()), f_title, f_body, f_label})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_title(&self)->crate::public_types::port_types_7f323fe93dec::T_LocalizedText{self.0.borrow().f_title.clone()}
    pub fn f_body(&self)->crate::public_types::port_types_7f323fe93dec::T_LocalizedText{self.0.borrow().f_body.clone()}
    pub fn f_label(&self)->crate::public_types::port_types_7f323fe93dec::T_LocalizedText{self.0.borrow().f_label.clone()}
}

struct D_ConnectorAccountButton {
    identity: std::rc::Rc<()>,
    f_label: crate::public_types::port_types_7f323fe93dec::T_LocalizedText,
    f_command: crate::public_types::port_types_822f756e8f6c::T_ConnectorAccountCommand,
    f_variant: super::MaybeMissing<crate::public_types::S_bd0adb0f7686a86819b576a195d24d44274f676b36ca9a12af03bc899c5b26ec>,
    f_confirm: super::MaybeMissing<crate::public_types::port_types_822f756e8f6c::T_ConnectorAccountConfirmation>,
}
#[derive(Clone)] pub struct T_ConnectorAccountButton(std::rc::Rc<std::cell::RefCell<D_ConnectorAccountButton>>);
impl T_ConnectorAccountButton {
    pub fn new(f_label: crate::public_types::port_types_7f323fe93dec::T_LocalizedText, f_command: crate::public_types::port_types_822f756e8f6c::T_ConnectorAccountCommand, f_variant: super::MaybeMissing<crate::public_types::S_bd0adb0f7686a86819b576a195d24d44274f676b36ca9a12af03bc899c5b26ec>, f_confirm: super::MaybeMissing<crate::public_types::port_types_822f756e8f6c::T_ConnectorAccountConfirmation>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_ConnectorAccountButton{identity: std::rc::Rc::new(()), f_label, f_command, f_variant, f_confirm})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_label(&self)->crate::public_types::port_types_7f323fe93dec::T_LocalizedText{self.0.borrow().f_label.clone()}
    pub fn f_command(&self)->crate::public_types::port_types_822f756e8f6c::T_ConnectorAccountCommand{self.0.borrow().f_command.clone()}
    pub fn f_variant(&self)->super::MaybeMissing<crate::public_types::S_bd0adb0f7686a86819b576a195d24d44274f676b36ca9a12af03bc899c5b26ec>{self.0.borrow().f_variant.clone()}
    pub fn f_confirm(&self)->super::MaybeMissing<crate::public_types::port_types_822f756e8f6c::T_ConnectorAccountConfirmation>{self.0.borrow().f_confirm.clone()}
}

struct B_N_ConnectorAccountCommand_1 {
    identity: std::rc::Rc<()>,
    f_kind: crate::public_types::S_db44f7fb88e027e9c2e4bcdaf66767d4b212c0dc8ec2a5631c2a1e0ba4641593,
    f_operation: crate::wire::WireText,
}
#[derive(Clone)] pub struct N_ConnectorAccountCommand_1(std::rc::Rc<std::cell::RefCell<B_N_ConnectorAccountCommand_1>>);
impl N_ConnectorAccountCommand_1 {
    pub fn new(f_kind: crate::public_types::S_db44f7fb88e027e9c2e4bcdaf66767d4b212c0dc8ec2a5631c2a1e0ba4641593, f_operation: crate::wire::WireText)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_ConnectorAccountCommand_1{identity: std::rc::Rc::new(()), f_kind, f_operation})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_kind(&self)->crate::public_types::S_db44f7fb88e027e9c2e4bcdaf66767d4b212c0dc8ec2a5631c2a1e0ba4641593{self.0.borrow().f_kind.clone()}
    pub fn f_operation(&self)->crate::wire::WireText{self.0.borrow().f_operation.clone()}
}
pub struct Z_N_ConnectorAccountCommand_1 {
    f_kind: crate::public_types::S_db44f7fb88e027e9c2e4bcdaf66767d4b212c0dc8ec2a5631c2a1e0ba4641593,
    f_operation: crate::wire::WireText,
}
impl Z_N_ConnectorAccountCommand_1 {
    pub fn new(f_kind: crate::public_types::S_db44f7fb88e027e9c2e4bcdaf66767d4b212c0dc8ec2a5631c2a1e0ba4641593, f_operation: crate::wire::WireText)->Self{Self{f_kind, f_operation}}
    pub fn f_kind(&self)->&crate::public_types::S_db44f7fb88e027e9c2e4bcdaf66767d4b212c0dc8ec2a5631c2a1e0ba4641593{&self.f_kind}
    pub fn f_operation(&self)->&crate::wire::WireText{&self.f_operation}
}

struct B_N_ConnectorAccountCommand_2 {
    identity: std::rc::Rc<()>,
    f_kind: crate::public_types::S_83de6c23768a3f3d45062c2222faf1b857db3f7d181fe29323cb7f73300ca16a,
}
#[derive(Clone)] pub struct N_ConnectorAccountCommand_2(std::rc::Rc<std::cell::RefCell<B_N_ConnectorAccountCommand_2>>);
impl N_ConnectorAccountCommand_2 {
    pub fn new(f_kind: crate::public_types::S_83de6c23768a3f3d45062c2222faf1b857db3f7d181fe29323cb7f73300ca16a)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_ConnectorAccountCommand_2{identity: std::rc::Rc::new(()), f_kind})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_kind(&self)->crate::public_types::S_83de6c23768a3f3d45062c2222faf1b857db3f7d181fe29323cb7f73300ca16a{self.0.borrow().f_kind.clone()}
}
pub struct Z_N_ConnectorAccountCommand_2 {
    f_kind: crate::public_types::S_83de6c23768a3f3d45062c2222faf1b857db3f7d181fe29323cb7f73300ca16a,
}
impl Z_N_ConnectorAccountCommand_2 {
    pub fn new(f_kind: crate::public_types::S_83de6c23768a3f3d45062c2222faf1b857db3f7d181fe29323cb7f73300ca16a)->Self{Self{f_kind}}
    pub fn f_kind(&self)->&crate::public_types::S_83de6c23768a3f3d45062c2222faf1b857db3f7d181fe29323cb7f73300ca16a{&self.f_kind}
}

struct B_N_ConnectorAccountCommand_3 {
    identity: std::rc::Rc<()>,
    f_kind: crate::public_types::S_c612f65af5874764be593c83fc2bb1186d8ef8a136968c740c1cb611d43898d9,
}
#[derive(Clone)] pub struct N_ConnectorAccountCommand_3(std::rc::Rc<std::cell::RefCell<B_N_ConnectorAccountCommand_3>>);
impl N_ConnectorAccountCommand_3 {
    pub fn new(f_kind: crate::public_types::S_c612f65af5874764be593c83fc2bb1186d8ef8a136968c740c1cb611d43898d9)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_ConnectorAccountCommand_3{identity: std::rc::Rc::new(()), f_kind})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_kind(&self)->crate::public_types::S_c612f65af5874764be593c83fc2bb1186d8ef8a136968c740c1cb611d43898d9{self.0.borrow().f_kind.clone()}
}
pub struct Z_N_ConnectorAccountCommand_3 {
    f_kind: crate::public_types::S_c612f65af5874764be593c83fc2bb1186d8ef8a136968c740c1cb611d43898d9,
}
impl Z_N_ConnectorAccountCommand_3 {
    pub fn new(f_kind: crate::public_types::S_c612f65af5874764be593c83fc2bb1186d8ef8a136968c740c1cb611d43898d9)->Self{Self{f_kind}}
    pub fn f_kind(&self)->&crate::public_types::S_c612f65af5874764be593c83fc2bb1186d8ef8a136968c740c1cb611d43898d9{&self.f_kind}
}

#[derive(Clone)] pub enum U_ConnectorAccountCommand_0 { V0(crate::public_types::port_types_822f756e8f6c::N_ConnectorAccountCommand_1), V1(crate::public_types::port_types_822f756e8f6c::N_ConnectorAccountCommand_2), V2(crate::public_types::port_types_822f756e8f6c::N_ConnectorAccountCommand_3) }

pub enum R_U_ConnectorAccountCommand_0 { V0(super::Snapshot<crate::public_types::port_types_822f756e8f6c::Z_N_ConnectorAccountCommand_1>), V1(super::Snapshot<crate::public_types::port_types_822f756e8f6c::Z_N_ConnectorAccountCommand_2>), V2(super::Snapshot<crate::public_types::port_types_822f756e8f6c::Z_N_ConnectorAccountCommand_3>) }

pub type T_ConnectorAccountCommand = crate::public_types::port_types_822f756e8f6c::U_ConnectorAccountCommand_0;

struct D_ConnectorAccountNote {
    identity: std::rc::Rc<()>,
    f_text: crate::public_types::port_types_7f323fe93dec::T_LocalizedText,
    f_button: super::MaybeMissing<crate::public_types::port_types_822f756e8f6c::T_ConnectorAccountButton>,
}
#[derive(Clone)] pub struct T_ConnectorAccountNote(std::rc::Rc<std::cell::RefCell<D_ConnectorAccountNote>>);
impl T_ConnectorAccountNote {
    pub fn new(f_text: crate::public_types::port_types_7f323fe93dec::T_LocalizedText, f_button: super::MaybeMissing<crate::public_types::port_types_822f756e8f6c::T_ConnectorAccountButton>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_ConnectorAccountNote{identity: std::rc::Rc::new(()), f_text, f_button})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_text(&self)->crate::public_types::port_types_7f323fe93dec::T_LocalizedText{self.0.borrow().f_text.clone()}
    pub fn f_button(&self)->super::MaybeMissing<crate::public_types::port_types_822f756e8f6c::T_ConnectorAccountButton>{self.0.borrow().f_button.clone()}
}

struct D_ConnectorAccountFailure {
    identity: std::rc::Rc<()>,
    f_text: crate::public_types::port_types_7f323fe93dec::T_LocalizedText,
    f_details: super::MaybeMissing<super::ReadonlyArray<crate::wire::WireText>>,
}
#[derive(Clone)] pub struct T_ConnectorAccountFailure(std::rc::Rc<std::cell::RefCell<D_ConnectorAccountFailure>>);
impl T_ConnectorAccountFailure {
    pub fn new(f_text: crate::public_types::port_types_7f323fe93dec::T_LocalizedText, f_details: super::MaybeMissing<super::ReadonlyArray<crate::wire::WireText>>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_ConnectorAccountFailure{identity: std::rc::Rc::new(()), f_text, f_details})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_text(&self)->crate::public_types::port_types_7f323fe93dec::T_LocalizedText{self.0.borrow().f_text.clone()}
    pub fn f_details(&self)->super::MaybeMissing<super::ReadonlyArray<crate::wire::WireText>>{self.0.borrow().f_details.clone()}
}

struct B_N_ConnectorAccountCopy_0 {
    identity: std::rc::Rc<()>,
    f_title: crate::public_types::port_types_7f323fe93dec::T_LocalizedText,
    f_body: crate::public_types::port_types_7f323fe93dec::T_LocalizedText,
    f_connect: crate::public_types::port_types_7f323fe93dec::T_LocalizedText,
}
#[derive(Clone)] pub struct N_ConnectorAccountCopy_0(std::rc::Rc<std::cell::RefCell<B_N_ConnectorAccountCopy_0>>);
impl N_ConnectorAccountCopy_0 {
    pub fn new(f_title: crate::public_types::port_types_7f323fe93dec::T_LocalizedText, f_body: crate::public_types::port_types_7f323fe93dec::T_LocalizedText, f_connect: crate::public_types::port_types_7f323fe93dec::T_LocalizedText)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_ConnectorAccountCopy_0{identity: std::rc::Rc::new(()), f_title, f_body, f_connect})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_title(&self)->crate::public_types::port_types_7f323fe93dec::T_LocalizedText{self.0.borrow().f_title.clone()}
    pub fn f_body(&self)->crate::public_types::port_types_7f323fe93dec::T_LocalizedText{self.0.borrow().f_body.clone()}
    pub fn f_connect(&self)->crate::public_types::port_types_7f323fe93dec::T_LocalizedText{self.0.borrow().f_connect.clone()}
}

struct D_ConnectorAccountCopy {
    identity: std::rc::Rc<()>,
    f_title: crate::public_types::port_types_7f323fe93dec::T_LocalizedText,
    f_hint: crate::public_types::port_types_7f323fe93dec::T_LocalizedText,
    f_activation: crate::public_types::port_types_822f756e8f6c::N_ConnectorAccountCopy_0,
}
#[derive(Clone)] pub struct T_ConnectorAccountCopy(std::rc::Rc<std::cell::RefCell<D_ConnectorAccountCopy>>);
impl T_ConnectorAccountCopy {
    pub fn new(f_title: crate::public_types::port_types_7f323fe93dec::T_LocalizedText, f_hint: crate::public_types::port_types_7f323fe93dec::T_LocalizedText, f_activation: crate::public_types::port_types_822f756e8f6c::N_ConnectorAccountCopy_0)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_ConnectorAccountCopy{identity: std::rc::Rc::new(()), f_title, f_hint, f_activation})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_title(&self)->crate::public_types::port_types_7f323fe93dec::T_LocalizedText{self.0.borrow().f_title.clone()}
    pub fn f_hint(&self)->crate::public_types::port_types_7f323fe93dec::T_LocalizedText{self.0.borrow().f_hint.clone()}
    pub fn f_activation(&self)->crate::public_types::port_types_822f756e8f6c::N_ConnectorAccountCopy_0{self.0.borrow().f_activation.clone()}
}

struct D_ConnectorAccountOperation<P_0: super::StringValue> {
    identity: std::rc::Rc<()>,
    f_kind: P_0,
    f_notice: super::MaybeMissing<crate::public_types::port_types_7f323fe93dec::T_LocalizedText>,
}
#[derive(Clone)] pub struct T_ConnectorAccountOperation<P_0: super::StringValue>(std::rc::Rc<std::cell::RefCell<D_ConnectorAccountOperation<P_0>>>);
impl<P_0: super::StringValue> T_ConnectorAccountOperation<P_0> {
    pub fn new(f_kind: P_0, f_notice: super::MaybeMissing<crate::public_types::port_types_7f323fe93dec::T_LocalizedText>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_ConnectorAccountOperation{identity: std::rc::Rc::new(()), f_kind, f_notice})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_kind(&self)->P_0{self.0.borrow().f_kind.clone()}
    pub fn f_notice(&self)->super::MaybeMissing<crate::public_types::port_types_7f323fe93dec::T_LocalizedText>{self.0.borrow().f_notice.clone()}
}

struct B_G_3b379d6b8f7787344f939993f140f2f512dc671132789c7eea49f686891465b9 {
    identity: std::rc::Rc<()>,
    f_account: crate::public_types::port_types_d5014f957f21::T_DingtalkAccountState,
    f_operation: super::MaybeMissing<crate::public_types::port_types_822f756e8f6c::G_b56d2b92a21afcc0c101da5e6ca329c7b2d0ef7afc1b3be295449174612a8bf8>,
    f_result: super::MaybeMissing<crate::public_types::port_types_822f756e8f6c::G_b268fd60db75c67733aee495d3a915c833d15801457d9f678a59358be82d8467>,
}
#[derive(Clone)] pub struct G_3b379d6b8f7787344f939993f140f2f512dc671132789c7eea49f686891465b9(std::rc::Rc<std::cell::RefCell<B_G_3b379d6b8f7787344f939993f140f2f512dc671132789c7eea49f686891465b9>>);
impl G_3b379d6b8f7787344f939993f140f2f512dc671132789c7eea49f686891465b9 {
    pub fn new(f_account: crate::public_types::port_types_d5014f957f21::T_DingtalkAccountState, f_operation: super::MaybeMissing<crate::public_types::port_types_822f756e8f6c::G_b56d2b92a21afcc0c101da5e6ca329c7b2d0ef7afc1b3be295449174612a8bf8>, f_result: super::MaybeMissing<crate::public_types::port_types_822f756e8f6c::G_b268fd60db75c67733aee495d3a915c833d15801457d9f678a59358be82d8467>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_G_3b379d6b8f7787344f939993f140f2f512dc671132789c7eea49f686891465b9{identity: std::rc::Rc::new(()), f_account, f_operation, f_result})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_account(&self)->crate::public_types::port_types_d5014f957f21::T_DingtalkAccountState{self.0.borrow().f_account.clone()}
    pub fn f_operation(&self)->super::MaybeMissing<crate::public_types::port_types_822f756e8f6c::G_b56d2b92a21afcc0c101da5e6ca329c7b2d0ef7afc1b3be295449174612a8bf8>{self.0.borrow().f_operation.clone()}
    pub fn f_result(&self)->super::MaybeMissing<crate::public_types::port_types_822f756e8f6c::G_b268fd60db75c67733aee495d3a915c833d15801457d9f678a59358be82d8467>{self.0.borrow().f_result.clone()}
}
pub struct Z_G_3b379d6b8f7787344f939993f140f2f512dc671132789c7eea49f686891465b9 {
    f_account: crate::public_types::port_types_d5014f957f21::R_U_DingtalkAccountState_0,
    f_operation: super::MaybeMissing<super::Snapshot<crate::public_types::port_types_822f756e8f6c::F_ConnectorOperation<crate::contracts::port_types_d5014f957f21::T_DingtalkOperationKind, crate::public_types::S_e879c89d4cc528bb5d63a9b7a487c09ad4f5d8536e33f57659248d1ec5a789f4>>>,
    f_result: super::MaybeMissing<super::Snapshot<crate::public_types::port_types_822f756e8f6c::Z_G_b268fd60db75c67733aee495d3a915c833d15801457d9f678a59358be82d8467>>,
}
impl Z_G_3b379d6b8f7787344f939993f140f2f512dc671132789c7eea49f686891465b9 {
    pub fn new(f_account: crate::public_types::port_types_d5014f957f21::R_U_DingtalkAccountState_0, f_operation: super::MaybeMissing<super::Snapshot<crate::public_types::port_types_822f756e8f6c::F_ConnectorOperation<crate::contracts::port_types_d5014f957f21::T_DingtalkOperationKind, crate::public_types::S_e879c89d4cc528bb5d63a9b7a487c09ad4f5d8536e33f57659248d1ec5a789f4>>>, f_result: super::MaybeMissing<super::Snapshot<crate::public_types::port_types_822f756e8f6c::Z_G_b268fd60db75c67733aee495d3a915c833d15801457d9f678a59358be82d8467>>)->Self{Self{f_account, f_operation, f_result}}
    pub fn f_account(&self)->&crate::public_types::port_types_d5014f957f21::R_U_DingtalkAccountState_0{&self.f_account}
    pub fn f_operation(&self)->&super::MaybeMissing<super::Snapshot<crate::public_types::port_types_822f756e8f6c::F_ConnectorOperation<crate::contracts::port_types_d5014f957f21::T_DingtalkOperationKind, crate::public_types::S_e879c89d4cc528bb5d63a9b7a487c09ad4f5d8536e33f57659248d1ec5a789f4>>>{&self.f_operation}
    pub fn f_result(&self)->&super::MaybeMissing<super::Snapshot<crate::public_types::port_types_822f756e8f6c::Z_G_b268fd60db75c67733aee495d3a915c833d15801457d9f678a59358be82d8467>>{&self.f_result}
}

pub type G_b56d2b92a21afcc0c101da5e6ca329c7b2d0ef7afc1b3be295449174612a8bf8 = crate::public_types::port_types_822f756e8f6c::T_ConnectorOperation<crate::contracts::port_types_d5014f957f21::T_DingtalkOperationKind, crate::public_types::S_e879c89d4cc528bb5d63a9b7a487c09ad4f5d8536e33f57659248d1ec5a789f4>;

struct B_G_b268fd60db75c67733aee495d3a915c833d15801457d9f678a59358be82d8467 {
    identity: std::rc::Rc<()>,
    f_id: crate::brands::port_types_822f756e8f6c::T_ConnectorOperationId,
    f_kind: crate::contracts::port_types_d5014f957f21::T_DingtalkOperationKind,
    f_outcome: crate::public_types::S_6550aabe3786593ffbb1766f49ec5d85da7d021fcff54363b445507b24e5f38c,
    f_failure: super::MaybeMissing<crate::public_types::port_types_77867c68700d::G_c1991b9271b427039a26fb895ee1728f77e0c2798df92839f3980fc6be94e1db>,
}
#[derive(Clone)] pub struct G_b268fd60db75c67733aee495d3a915c833d15801457d9f678a59358be82d8467(std::rc::Rc<std::cell::RefCell<B_G_b268fd60db75c67733aee495d3a915c833d15801457d9f678a59358be82d8467>>);
impl G_b268fd60db75c67733aee495d3a915c833d15801457d9f678a59358be82d8467 {
    pub fn new(f_id: crate::brands::port_types_822f756e8f6c::T_ConnectorOperationId, f_kind: crate::contracts::port_types_d5014f957f21::T_DingtalkOperationKind, f_outcome: crate::public_types::S_6550aabe3786593ffbb1766f49ec5d85da7d021fcff54363b445507b24e5f38c, f_failure: super::MaybeMissing<crate::public_types::port_types_77867c68700d::G_c1991b9271b427039a26fb895ee1728f77e0c2798df92839f3980fc6be94e1db>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_G_b268fd60db75c67733aee495d3a915c833d15801457d9f678a59358be82d8467{identity: std::rc::Rc::new(()), f_id, f_kind, f_outcome, f_failure})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_id(&self)->crate::brands::port_types_822f756e8f6c::T_ConnectorOperationId{self.0.borrow().f_id.clone()}
    pub fn f_kind(&self)->crate::contracts::port_types_d5014f957f21::T_DingtalkOperationKind{self.0.borrow().f_kind.clone()}
    pub fn f_outcome(&self)->crate::public_types::S_6550aabe3786593ffbb1766f49ec5d85da7d021fcff54363b445507b24e5f38c{self.0.borrow().f_outcome.clone()}
    pub fn f_failure(&self)->super::MaybeMissing<crate::public_types::port_types_77867c68700d::G_c1991b9271b427039a26fb895ee1728f77e0c2798df92839f3980fc6be94e1db>{self.0.borrow().f_failure.clone()}
}
pub struct Z_G_b268fd60db75c67733aee495d3a915c833d15801457d9f678a59358be82d8467 {
    f_id: crate::brands::port_types_822f756e8f6c::T_ConnectorOperationId,
    f_kind: crate::contracts::port_types_d5014f957f21::T_DingtalkOperationKind,
    f_outcome: crate::public_types::S_6550aabe3786593ffbb1766f49ec5d85da7d021fcff54363b445507b24e5f38c,
    f_failure: super::MaybeMissing<super::Snapshot<crate::public_types::port_types_77867c68700d::Z_G_c1991b9271b427039a26fb895ee1728f77e0c2798df92839f3980fc6be94e1db>>,
}
impl Z_G_b268fd60db75c67733aee495d3a915c833d15801457d9f678a59358be82d8467 {
    pub fn new(f_id: crate::brands::port_types_822f756e8f6c::T_ConnectorOperationId, f_kind: crate::contracts::port_types_d5014f957f21::T_DingtalkOperationKind, f_outcome: crate::public_types::S_6550aabe3786593ffbb1766f49ec5d85da7d021fcff54363b445507b24e5f38c, f_failure: super::MaybeMissing<super::Snapshot<crate::public_types::port_types_77867c68700d::Z_G_c1991b9271b427039a26fb895ee1728f77e0c2798df92839f3980fc6be94e1db>>)->Self{Self{f_id, f_kind, f_outcome, f_failure}}
    pub fn f_id(&self)->&crate::brands::port_types_822f756e8f6c::T_ConnectorOperationId{&self.f_id}
    pub fn f_kind(&self)->&crate::contracts::port_types_d5014f957f21::T_DingtalkOperationKind{&self.f_kind}
    pub fn f_outcome(&self)->&crate::public_types::S_6550aabe3786593ffbb1766f49ec5d85da7d021fcff54363b445507b24e5f38c{&self.f_outcome}
    pub fn f_failure(&self)->&super::MaybeMissing<super::Snapshot<crate::public_types::port_types_77867c68700d::Z_G_c1991b9271b427039a26fb895ee1728f77e0c2798df92839f3980fc6be94e1db>>{&self.f_failure}
}

struct B_G_a08958ec1659c222ad515f1aa2fd02aa4024b9fa6607097b04b00124cec98234 {
    identity: std::rc::Rc<()>,
    f_account: crate::public_types::port_types_3164ad5b6472::T_FeishuAccountState,
    f_operation: super::MaybeMissing<crate::public_types::port_types_822f756e8f6c::G_00c0cbec8ac647e733c5fa6297f784607fde7e3cb936fe2f57eb8d2fc2922cf9>,
    f_result: super::MaybeMissing<crate::public_types::port_types_822f756e8f6c::G_b6f27e82cc31b086f8698cb2f67db74d9639f393a8951f46e04a16b8f5f7b0a8>,
}
#[derive(Clone)] pub struct G_a08958ec1659c222ad515f1aa2fd02aa4024b9fa6607097b04b00124cec98234(std::rc::Rc<std::cell::RefCell<B_G_a08958ec1659c222ad515f1aa2fd02aa4024b9fa6607097b04b00124cec98234>>);
impl G_a08958ec1659c222ad515f1aa2fd02aa4024b9fa6607097b04b00124cec98234 {
    pub fn new(f_account: crate::public_types::port_types_3164ad5b6472::T_FeishuAccountState, f_operation: super::MaybeMissing<crate::public_types::port_types_822f756e8f6c::G_00c0cbec8ac647e733c5fa6297f784607fde7e3cb936fe2f57eb8d2fc2922cf9>, f_result: super::MaybeMissing<crate::public_types::port_types_822f756e8f6c::G_b6f27e82cc31b086f8698cb2f67db74d9639f393a8951f46e04a16b8f5f7b0a8>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_G_a08958ec1659c222ad515f1aa2fd02aa4024b9fa6607097b04b00124cec98234{identity: std::rc::Rc::new(()), f_account, f_operation, f_result})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_account(&self)->crate::public_types::port_types_3164ad5b6472::T_FeishuAccountState{self.0.borrow().f_account.clone()}
    pub fn f_operation(&self)->super::MaybeMissing<crate::public_types::port_types_822f756e8f6c::G_00c0cbec8ac647e733c5fa6297f784607fde7e3cb936fe2f57eb8d2fc2922cf9>{self.0.borrow().f_operation.clone()}
    pub fn f_result(&self)->super::MaybeMissing<crate::public_types::port_types_822f756e8f6c::G_b6f27e82cc31b086f8698cb2f67db74d9639f393a8951f46e04a16b8f5f7b0a8>{self.0.borrow().f_result.clone()}
}
pub struct Z_G_a08958ec1659c222ad515f1aa2fd02aa4024b9fa6607097b04b00124cec98234 {
    f_account: crate::public_types::port_types_3164ad5b6472::R_U_FeishuAccountState_0,
    f_operation: super::MaybeMissing<super::Snapshot<crate::public_types::port_types_822f756e8f6c::F_ConnectorOperation<crate::contracts::port_types_3164ad5b6472::T_FeishuOperationKind, crate::public_types::S_efb9258c33f59f6b4cf107dad6ec033a980afc8d97889b081d0ab4c31a7d70e9>>>,
    f_result: super::MaybeMissing<super::Snapshot<crate::public_types::port_types_822f756e8f6c::Z_G_b6f27e82cc31b086f8698cb2f67db74d9639f393a8951f46e04a16b8f5f7b0a8>>,
}
impl Z_G_a08958ec1659c222ad515f1aa2fd02aa4024b9fa6607097b04b00124cec98234 {
    pub fn new(f_account: crate::public_types::port_types_3164ad5b6472::R_U_FeishuAccountState_0, f_operation: super::MaybeMissing<super::Snapshot<crate::public_types::port_types_822f756e8f6c::F_ConnectorOperation<crate::contracts::port_types_3164ad5b6472::T_FeishuOperationKind, crate::public_types::S_efb9258c33f59f6b4cf107dad6ec033a980afc8d97889b081d0ab4c31a7d70e9>>>, f_result: super::MaybeMissing<super::Snapshot<crate::public_types::port_types_822f756e8f6c::Z_G_b6f27e82cc31b086f8698cb2f67db74d9639f393a8951f46e04a16b8f5f7b0a8>>)->Self{Self{f_account, f_operation, f_result}}
    pub fn f_account(&self)->&crate::public_types::port_types_3164ad5b6472::R_U_FeishuAccountState_0{&self.f_account}
    pub fn f_operation(&self)->&super::MaybeMissing<super::Snapshot<crate::public_types::port_types_822f756e8f6c::F_ConnectorOperation<crate::contracts::port_types_3164ad5b6472::T_FeishuOperationKind, crate::public_types::S_efb9258c33f59f6b4cf107dad6ec033a980afc8d97889b081d0ab4c31a7d70e9>>>{&self.f_operation}
    pub fn f_result(&self)->&super::MaybeMissing<super::Snapshot<crate::public_types::port_types_822f756e8f6c::Z_G_b6f27e82cc31b086f8698cb2f67db74d9639f393a8951f46e04a16b8f5f7b0a8>>{&self.f_result}
}

pub type G_00c0cbec8ac647e733c5fa6297f784607fde7e3cb936fe2f57eb8d2fc2922cf9 = crate::public_types::port_types_822f756e8f6c::T_ConnectorOperation<crate::contracts::port_types_3164ad5b6472::T_FeishuOperationKind, crate::public_types::S_efb9258c33f59f6b4cf107dad6ec033a980afc8d97889b081d0ab4c31a7d70e9>;

struct B_G_b6f27e82cc31b086f8698cb2f67db74d9639f393a8951f46e04a16b8f5f7b0a8 {
    identity: std::rc::Rc<()>,
    f_id: crate::brands::port_types_822f756e8f6c::T_ConnectorOperationId,
    f_kind: crate::contracts::port_types_3164ad5b6472::T_FeishuOperationKind,
    f_outcome: crate::public_types::S_6550aabe3786593ffbb1766f49ec5d85da7d021fcff54363b445507b24e5f38c,
    f_failure: super::MaybeMissing<crate::public_types::port_types_77867c68700d::G_04b484299d5e5ef05cef6dbf006d5d943c7f8b266facace8190c71d3e224de9a>,
}
#[derive(Clone)] pub struct G_b6f27e82cc31b086f8698cb2f67db74d9639f393a8951f46e04a16b8f5f7b0a8(std::rc::Rc<std::cell::RefCell<B_G_b6f27e82cc31b086f8698cb2f67db74d9639f393a8951f46e04a16b8f5f7b0a8>>);
impl G_b6f27e82cc31b086f8698cb2f67db74d9639f393a8951f46e04a16b8f5f7b0a8 {
    pub fn new(f_id: crate::brands::port_types_822f756e8f6c::T_ConnectorOperationId, f_kind: crate::contracts::port_types_3164ad5b6472::T_FeishuOperationKind, f_outcome: crate::public_types::S_6550aabe3786593ffbb1766f49ec5d85da7d021fcff54363b445507b24e5f38c, f_failure: super::MaybeMissing<crate::public_types::port_types_77867c68700d::G_04b484299d5e5ef05cef6dbf006d5d943c7f8b266facace8190c71d3e224de9a>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_G_b6f27e82cc31b086f8698cb2f67db74d9639f393a8951f46e04a16b8f5f7b0a8{identity: std::rc::Rc::new(()), f_id, f_kind, f_outcome, f_failure})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_id(&self)->crate::brands::port_types_822f756e8f6c::T_ConnectorOperationId{self.0.borrow().f_id.clone()}
    pub fn f_kind(&self)->crate::contracts::port_types_3164ad5b6472::T_FeishuOperationKind{self.0.borrow().f_kind.clone()}
    pub fn f_outcome(&self)->crate::public_types::S_6550aabe3786593ffbb1766f49ec5d85da7d021fcff54363b445507b24e5f38c{self.0.borrow().f_outcome.clone()}
    pub fn f_failure(&self)->super::MaybeMissing<crate::public_types::port_types_77867c68700d::G_04b484299d5e5ef05cef6dbf006d5d943c7f8b266facace8190c71d3e224de9a>{self.0.borrow().f_failure.clone()}
}
pub struct Z_G_b6f27e82cc31b086f8698cb2f67db74d9639f393a8951f46e04a16b8f5f7b0a8 {
    f_id: crate::brands::port_types_822f756e8f6c::T_ConnectorOperationId,
    f_kind: crate::contracts::port_types_3164ad5b6472::T_FeishuOperationKind,
    f_outcome: crate::public_types::S_6550aabe3786593ffbb1766f49ec5d85da7d021fcff54363b445507b24e5f38c,
    f_failure: super::MaybeMissing<super::Snapshot<crate::public_types::port_types_77867c68700d::Z_G_04b484299d5e5ef05cef6dbf006d5d943c7f8b266facace8190c71d3e224de9a>>,
}
impl Z_G_b6f27e82cc31b086f8698cb2f67db74d9639f393a8951f46e04a16b8f5f7b0a8 {
    pub fn new(f_id: crate::brands::port_types_822f756e8f6c::T_ConnectorOperationId, f_kind: crate::contracts::port_types_3164ad5b6472::T_FeishuOperationKind, f_outcome: crate::public_types::S_6550aabe3786593ffbb1766f49ec5d85da7d021fcff54363b445507b24e5f38c, f_failure: super::MaybeMissing<super::Snapshot<crate::public_types::port_types_77867c68700d::Z_G_04b484299d5e5ef05cef6dbf006d5d943c7f8b266facace8190c71d3e224de9a>>)->Self{Self{f_id, f_kind, f_outcome, f_failure}}
    pub fn f_id(&self)->&crate::brands::port_types_822f756e8f6c::T_ConnectorOperationId{&self.f_id}
    pub fn f_kind(&self)->&crate::contracts::port_types_3164ad5b6472::T_FeishuOperationKind{&self.f_kind}
    pub fn f_outcome(&self)->&crate::public_types::S_6550aabe3786593ffbb1766f49ec5d85da7d021fcff54363b445507b24e5f38c{&self.f_outcome}
    pub fn f_failure(&self)->&super::MaybeMissing<super::Snapshot<crate::public_types::port_types_77867c68700d::Z_G_04b484299d5e5ef05cef6dbf006d5d943c7f8b266facace8190c71d3e224de9a>>{&self.f_failure}
}

struct B_G_2e01ff3d831d57f613a895498cec596214deb9bcb5545841e0c7c3014388a16f {
    identity: std::rc::Rc<()>,
    f_account: crate::public_types::port_types_d9cc9e3bc522::T_TencentMeetingAccountState,
    f_operation: super::MaybeMissing<crate::public_types::port_types_822f756e8f6c::G_a5ad4f6625d33c4851977188bcada9a4b8d3259ac6caa1b8e0375d4e848c8d64>,
    f_result: super::MaybeMissing<crate::public_types::port_types_822f756e8f6c::G_eb9ab9b105bb4f91b0519e588a5a86cf6c778e0a81bf1fc3685579edc8e87b00>,
}
#[derive(Clone)] pub struct G_2e01ff3d831d57f613a895498cec596214deb9bcb5545841e0c7c3014388a16f(std::rc::Rc<std::cell::RefCell<B_G_2e01ff3d831d57f613a895498cec596214deb9bcb5545841e0c7c3014388a16f>>);
impl G_2e01ff3d831d57f613a895498cec596214deb9bcb5545841e0c7c3014388a16f {
    pub fn new(f_account: crate::public_types::port_types_d9cc9e3bc522::T_TencentMeetingAccountState, f_operation: super::MaybeMissing<crate::public_types::port_types_822f756e8f6c::G_a5ad4f6625d33c4851977188bcada9a4b8d3259ac6caa1b8e0375d4e848c8d64>, f_result: super::MaybeMissing<crate::public_types::port_types_822f756e8f6c::G_eb9ab9b105bb4f91b0519e588a5a86cf6c778e0a81bf1fc3685579edc8e87b00>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_G_2e01ff3d831d57f613a895498cec596214deb9bcb5545841e0c7c3014388a16f{identity: std::rc::Rc::new(()), f_account, f_operation, f_result})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_account(&self)->crate::public_types::port_types_d9cc9e3bc522::T_TencentMeetingAccountState{self.0.borrow().f_account.clone()}
    pub fn f_operation(&self)->super::MaybeMissing<crate::public_types::port_types_822f756e8f6c::G_a5ad4f6625d33c4851977188bcada9a4b8d3259ac6caa1b8e0375d4e848c8d64>{self.0.borrow().f_operation.clone()}
    pub fn f_result(&self)->super::MaybeMissing<crate::public_types::port_types_822f756e8f6c::G_eb9ab9b105bb4f91b0519e588a5a86cf6c778e0a81bf1fc3685579edc8e87b00>{self.0.borrow().f_result.clone()}
}
pub struct Z_G_2e01ff3d831d57f613a895498cec596214deb9bcb5545841e0c7c3014388a16f {
    f_account: crate::public_types::port_types_d9cc9e3bc522::R_U_TencentMeetingAccountState_0,
    f_operation: super::MaybeMissing<super::Snapshot<crate::public_types::port_types_822f756e8f6c::F_ConnectorOperation<crate::contracts::port_types_d9cc9e3bc522::T_TencentMeetingOperationKind, crate::public_types::S_e879c89d4cc528bb5d63a9b7a487c09ad4f5d8536e33f57659248d1ec5a789f4>>>,
    f_result: super::MaybeMissing<super::Snapshot<crate::public_types::port_types_822f756e8f6c::Z_G_eb9ab9b105bb4f91b0519e588a5a86cf6c778e0a81bf1fc3685579edc8e87b00>>,
}
impl Z_G_2e01ff3d831d57f613a895498cec596214deb9bcb5545841e0c7c3014388a16f {
    pub fn new(f_account: crate::public_types::port_types_d9cc9e3bc522::R_U_TencentMeetingAccountState_0, f_operation: super::MaybeMissing<super::Snapshot<crate::public_types::port_types_822f756e8f6c::F_ConnectorOperation<crate::contracts::port_types_d9cc9e3bc522::T_TencentMeetingOperationKind, crate::public_types::S_e879c89d4cc528bb5d63a9b7a487c09ad4f5d8536e33f57659248d1ec5a789f4>>>, f_result: super::MaybeMissing<super::Snapshot<crate::public_types::port_types_822f756e8f6c::Z_G_eb9ab9b105bb4f91b0519e588a5a86cf6c778e0a81bf1fc3685579edc8e87b00>>)->Self{Self{f_account, f_operation, f_result}}
    pub fn f_account(&self)->&crate::public_types::port_types_d9cc9e3bc522::R_U_TencentMeetingAccountState_0{&self.f_account}
    pub fn f_operation(&self)->&super::MaybeMissing<super::Snapshot<crate::public_types::port_types_822f756e8f6c::F_ConnectorOperation<crate::contracts::port_types_d9cc9e3bc522::T_TencentMeetingOperationKind, crate::public_types::S_e879c89d4cc528bb5d63a9b7a487c09ad4f5d8536e33f57659248d1ec5a789f4>>>{&self.f_operation}
    pub fn f_result(&self)->&super::MaybeMissing<super::Snapshot<crate::public_types::port_types_822f756e8f6c::Z_G_eb9ab9b105bb4f91b0519e588a5a86cf6c778e0a81bf1fc3685579edc8e87b00>>{&self.f_result}
}

pub type G_a5ad4f6625d33c4851977188bcada9a4b8d3259ac6caa1b8e0375d4e848c8d64 = crate::public_types::port_types_822f756e8f6c::T_ConnectorOperation<crate::contracts::port_types_d9cc9e3bc522::T_TencentMeetingOperationKind, crate::public_types::S_e879c89d4cc528bb5d63a9b7a487c09ad4f5d8536e33f57659248d1ec5a789f4>;

struct B_G_eb9ab9b105bb4f91b0519e588a5a86cf6c778e0a81bf1fc3685579edc8e87b00 {
    identity: std::rc::Rc<()>,
    f_id: crate::brands::port_types_822f756e8f6c::T_ConnectorOperationId,
    f_kind: crate::contracts::port_types_d9cc9e3bc522::T_TencentMeetingOperationKind,
    f_outcome: crate::public_types::S_6550aabe3786593ffbb1766f49ec5d85da7d021fcff54363b445507b24e5f38c,
    f_failure: super::MaybeMissing<crate::public_types::port_types_77867c68700d::G_5c30498f46b55e4c273a63a86ed9aa3b742ca1e9f3cb3b7f1dfbadf8dc709731>,
}
#[derive(Clone)] pub struct G_eb9ab9b105bb4f91b0519e588a5a86cf6c778e0a81bf1fc3685579edc8e87b00(std::rc::Rc<std::cell::RefCell<B_G_eb9ab9b105bb4f91b0519e588a5a86cf6c778e0a81bf1fc3685579edc8e87b00>>);
impl G_eb9ab9b105bb4f91b0519e588a5a86cf6c778e0a81bf1fc3685579edc8e87b00 {
    pub fn new(f_id: crate::brands::port_types_822f756e8f6c::T_ConnectorOperationId, f_kind: crate::contracts::port_types_d9cc9e3bc522::T_TencentMeetingOperationKind, f_outcome: crate::public_types::S_6550aabe3786593ffbb1766f49ec5d85da7d021fcff54363b445507b24e5f38c, f_failure: super::MaybeMissing<crate::public_types::port_types_77867c68700d::G_5c30498f46b55e4c273a63a86ed9aa3b742ca1e9f3cb3b7f1dfbadf8dc709731>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_G_eb9ab9b105bb4f91b0519e588a5a86cf6c778e0a81bf1fc3685579edc8e87b00{identity: std::rc::Rc::new(()), f_id, f_kind, f_outcome, f_failure})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_id(&self)->crate::brands::port_types_822f756e8f6c::T_ConnectorOperationId{self.0.borrow().f_id.clone()}
    pub fn f_kind(&self)->crate::contracts::port_types_d9cc9e3bc522::T_TencentMeetingOperationKind{self.0.borrow().f_kind.clone()}
    pub fn f_outcome(&self)->crate::public_types::S_6550aabe3786593ffbb1766f49ec5d85da7d021fcff54363b445507b24e5f38c{self.0.borrow().f_outcome.clone()}
    pub fn f_failure(&self)->super::MaybeMissing<crate::public_types::port_types_77867c68700d::G_5c30498f46b55e4c273a63a86ed9aa3b742ca1e9f3cb3b7f1dfbadf8dc709731>{self.0.borrow().f_failure.clone()}
}
pub struct Z_G_eb9ab9b105bb4f91b0519e588a5a86cf6c778e0a81bf1fc3685579edc8e87b00 {
    f_id: crate::brands::port_types_822f756e8f6c::T_ConnectorOperationId,
    f_kind: crate::contracts::port_types_d9cc9e3bc522::T_TencentMeetingOperationKind,
    f_outcome: crate::public_types::S_6550aabe3786593ffbb1766f49ec5d85da7d021fcff54363b445507b24e5f38c,
    f_failure: super::MaybeMissing<super::Snapshot<crate::public_types::port_types_77867c68700d::Z_G_5c30498f46b55e4c273a63a86ed9aa3b742ca1e9f3cb3b7f1dfbadf8dc709731>>,
}
impl Z_G_eb9ab9b105bb4f91b0519e588a5a86cf6c778e0a81bf1fc3685579edc8e87b00 {
    pub fn new(f_id: crate::brands::port_types_822f756e8f6c::T_ConnectorOperationId, f_kind: crate::contracts::port_types_d9cc9e3bc522::T_TencentMeetingOperationKind, f_outcome: crate::public_types::S_6550aabe3786593ffbb1766f49ec5d85da7d021fcff54363b445507b24e5f38c, f_failure: super::MaybeMissing<super::Snapshot<crate::public_types::port_types_77867c68700d::Z_G_5c30498f46b55e4c273a63a86ed9aa3b742ca1e9f3cb3b7f1dfbadf8dc709731>>)->Self{Self{f_id, f_kind, f_outcome, f_failure}}
    pub fn f_id(&self)->&crate::brands::port_types_822f756e8f6c::T_ConnectorOperationId{&self.f_id}
    pub fn f_kind(&self)->&crate::contracts::port_types_d9cc9e3bc522::T_TencentMeetingOperationKind{&self.f_kind}
    pub fn f_outcome(&self)->&crate::public_types::S_6550aabe3786593ffbb1766f49ec5d85da7d021fcff54363b445507b24e5f38c{&self.f_outcome}
    pub fn f_failure(&self)->&super::MaybeMissing<super::Snapshot<crate::public_types::port_types_77867c68700d::Z_G_5c30498f46b55e4c273a63a86ed9aa3b742ca1e9f3cb3b7f1dfbadf8dc709731>>{&self.f_failure}
}

struct B_G_6db15b25f3fd63352905325c75eea2561de4022ed1246f27428f4f30bd0c6f36 {
    identity: std::rc::Rc<()>,
    f_account: crate::public_types::port_types_9fe1b17f69a1::T_WecomAccountState,
    f_operation: super::MaybeMissing<crate::public_types::port_types_822f756e8f6c::G_709315bde55e84abcfdd356633399ba5d4968047c95bde13bee0c26b06000bf2>,
    f_result: super::MaybeMissing<crate::public_types::port_types_822f756e8f6c::G_1b65bc37411b89db24f3275e74f7dcdf8cde516a14937acb376b97320d838dc8>,
}
#[derive(Clone)] pub struct G_6db15b25f3fd63352905325c75eea2561de4022ed1246f27428f4f30bd0c6f36(std::rc::Rc<std::cell::RefCell<B_G_6db15b25f3fd63352905325c75eea2561de4022ed1246f27428f4f30bd0c6f36>>);
impl G_6db15b25f3fd63352905325c75eea2561de4022ed1246f27428f4f30bd0c6f36 {
    pub fn new(f_account: crate::public_types::port_types_9fe1b17f69a1::T_WecomAccountState, f_operation: super::MaybeMissing<crate::public_types::port_types_822f756e8f6c::G_709315bde55e84abcfdd356633399ba5d4968047c95bde13bee0c26b06000bf2>, f_result: super::MaybeMissing<crate::public_types::port_types_822f756e8f6c::G_1b65bc37411b89db24f3275e74f7dcdf8cde516a14937acb376b97320d838dc8>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_G_6db15b25f3fd63352905325c75eea2561de4022ed1246f27428f4f30bd0c6f36{identity: std::rc::Rc::new(()), f_account, f_operation, f_result})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_account(&self)->crate::public_types::port_types_9fe1b17f69a1::T_WecomAccountState{self.0.borrow().f_account.clone()}
    pub fn f_operation(&self)->super::MaybeMissing<crate::public_types::port_types_822f756e8f6c::G_709315bde55e84abcfdd356633399ba5d4968047c95bde13bee0c26b06000bf2>{self.0.borrow().f_operation.clone()}
    pub fn f_result(&self)->super::MaybeMissing<crate::public_types::port_types_822f756e8f6c::G_1b65bc37411b89db24f3275e74f7dcdf8cde516a14937acb376b97320d838dc8>{self.0.borrow().f_result.clone()}
}
pub struct Z_G_6db15b25f3fd63352905325c75eea2561de4022ed1246f27428f4f30bd0c6f36 {
    f_account: super::Snapshot<crate::public_types::port_types_9fe1b17f69a1::F_WecomAccountState>,
    f_operation: super::MaybeMissing<super::Snapshot<crate::public_types::port_types_822f756e8f6c::F_ConnectorOperation<crate::contracts::port_types_9fe1b17f69a1::T_WecomOperationKind, crate::public_types::S_e9f85b9ef66350c6790b49ff20bcd88523925e19c09c465f26de0d1a1b915e66>>>,
    f_result: super::MaybeMissing<super::Snapshot<crate::public_types::port_types_822f756e8f6c::Z_G_1b65bc37411b89db24f3275e74f7dcdf8cde516a14937acb376b97320d838dc8>>,
}
impl Z_G_6db15b25f3fd63352905325c75eea2561de4022ed1246f27428f4f30bd0c6f36 {
    pub fn new(f_account: super::Snapshot<crate::public_types::port_types_9fe1b17f69a1::F_WecomAccountState>, f_operation: super::MaybeMissing<super::Snapshot<crate::public_types::port_types_822f756e8f6c::F_ConnectorOperation<crate::contracts::port_types_9fe1b17f69a1::T_WecomOperationKind, crate::public_types::S_e9f85b9ef66350c6790b49ff20bcd88523925e19c09c465f26de0d1a1b915e66>>>, f_result: super::MaybeMissing<super::Snapshot<crate::public_types::port_types_822f756e8f6c::Z_G_1b65bc37411b89db24f3275e74f7dcdf8cde516a14937acb376b97320d838dc8>>)->Self{Self{f_account, f_operation, f_result}}
    pub fn f_account(&self)->&super::Snapshot<crate::public_types::port_types_9fe1b17f69a1::F_WecomAccountState>{&self.f_account}
    pub fn f_operation(&self)->&super::MaybeMissing<super::Snapshot<crate::public_types::port_types_822f756e8f6c::F_ConnectorOperation<crate::contracts::port_types_9fe1b17f69a1::T_WecomOperationKind, crate::public_types::S_e9f85b9ef66350c6790b49ff20bcd88523925e19c09c465f26de0d1a1b915e66>>>{&self.f_operation}
    pub fn f_result(&self)->&super::MaybeMissing<super::Snapshot<crate::public_types::port_types_822f756e8f6c::Z_G_1b65bc37411b89db24f3275e74f7dcdf8cde516a14937acb376b97320d838dc8>>{&self.f_result}
}

pub type G_709315bde55e84abcfdd356633399ba5d4968047c95bde13bee0c26b06000bf2 = crate::public_types::port_types_822f756e8f6c::T_ConnectorOperation<crate::contracts::port_types_9fe1b17f69a1::T_WecomOperationKind, crate::public_types::S_e9f85b9ef66350c6790b49ff20bcd88523925e19c09c465f26de0d1a1b915e66>;

struct B_G_1b65bc37411b89db24f3275e74f7dcdf8cde516a14937acb376b97320d838dc8 {
    identity: std::rc::Rc<()>,
    f_id: crate::brands::port_types_822f756e8f6c::T_ConnectorOperationId,
    f_kind: crate::contracts::port_types_9fe1b17f69a1::T_WecomOperationKind,
    f_outcome: crate::public_types::S_6550aabe3786593ffbb1766f49ec5d85da7d021fcff54363b445507b24e5f38c,
    f_failure: super::MaybeMissing<crate::public_types::port_types_77867c68700d::G_37278e6aa3aaa25b354642e7225424517ac9e5c9fdfe1fb9222fbfca04c16377>,
}
#[derive(Clone)] pub struct G_1b65bc37411b89db24f3275e74f7dcdf8cde516a14937acb376b97320d838dc8(std::rc::Rc<std::cell::RefCell<B_G_1b65bc37411b89db24f3275e74f7dcdf8cde516a14937acb376b97320d838dc8>>);
impl G_1b65bc37411b89db24f3275e74f7dcdf8cde516a14937acb376b97320d838dc8 {
    pub fn new(f_id: crate::brands::port_types_822f756e8f6c::T_ConnectorOperationId, f_kind: crate::contracts::port_types_9fe1b17f69a1::T_WecomOperationKind, f_outcome: crate::public_types::S_6550aabe3786593ffbb1766f49ec5d85da7d021fcff54363b445507b24e5f38c, f_failure: super::MaybeMissing<crate::public_types::port_types_77867c68700d::G_37278e6aa3aaa25b354642e7225424517ac9e5c9fdfe1fb9222fbfca04c16377>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_G_1b65bc37411b89db24f3275e74f7dcdf8cde516a14937acb376b97320d838dc8{identity: std::rc::Rc::new(()), f_id, f_kind, f_outcome, f_failure})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_id(&self)->crate::brands::port_types_822f756e8f6c::T_ConnectorOperationId{self.0.borrow().f_id.clone()}
    pub fn f_kind(&self)->crate::contracts::port_types_9fe1b17f69a1::T_WecomOperationKind{self.0.borrow().f_kind.clone()}
    pub fn f_outcome(&self)->crate::public_types::S_6550aabe3786593ffbb1766f49ec5d85da7d021fcff54363b445507b24e5f38c{self.0.borrow().f_outcome.clone()}
    pub fn f_failure(&self)->super::MaybeMissing<crate::public_types::port_types_77867c68700d::G_37278e6aa3aaa25b354642e7225424517ac9e5c9fdfe1fb9222fbfca04c16377>{self.0.borrow().f_failure.clone()}
}
pub struct Z_G_1b65bc37411b89db24f3275e74f7dcdf8cde516a14937acb376b97320d838dc8 {
    f_id: crate::brands::port_types_822f756e8f6c::T_ConnectorOperationId,
    f_kind: crate::contracts::port_types_9fe1b17f69a1::T_WecomOperationKind,
    f_outcome: crate::public_types::S_6550aabe3786593ffbb1766f49ec5d85da7d021fcff54363b445507b24e5f38c,
    f_failure: super::MaybeMissing<super::Snapshot<crate::public_types::port_types_77867c68700d::Z_G_37278e6aa3aaa25b354642e7225424517ac9e5c9fdfe1fb9222fbfca04c16377>>,
}
impl Z_G_1b65bc37411b89db24f3275e74f7dcdf8cde516a14937acb376b97320d838dc8 {
    pub fn new(f_id: crate::brands::port_types_822f756e8f6c::T_ConnectorOperationId, f_kind: crate::contracts::port_types_9fe1b17f69a1::T_WecomOperationKind, f_outcome: crate::public_types::S_6550aabe3786593ffbb1766f49ec5d85da7d021fcff54363b445507b24e5f38c, f_failure: super::MaybeMissing<super::Snapshot<crate::public_types::port_types_77867c68700d::Z_G_37278e6aa3aaa25b354642e7225424517ac9e5c9fdfe1fb9222fbfca04c16377>>)->Self{Self{f_id, f_kind, f_outcome, f_failure}}
    pub fn f_id(&self)->&crate::brands::port_types_822f756e8f6c::T_ConnectorOperationId{&self.f_id}
    pub fn f_kind(&self)->&crate::contracts::port_types_9fe1b17f69a1::T_WecomOperationKind{&self.f_kind}
    pub fn f_outcome(&self)->&crate::public_types::S_6550aabe3786593ffbb1766f49ec5d85da7d021fcff54363b445507b24e5f38c{&self.f_outcome}
    pub fn f_failure(&self)->&super::MaybeMissing<super::Snapshot<crate::public_types::port_types_77867c68700d::Z_G_37278e6aa3aaa25b354642e7225424517ac9e5c9fdfe1fb9222fbfca04c16377>>{&self.f_failure}
}


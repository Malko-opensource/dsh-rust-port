#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_SessionTitleSnapshot {
    identity: std::rc::Rc<()>,
    f_title: crate::wire::WireText,
    f_messageSeqs: super::NativeArray<crate::brands::port_types_22a48cfd3f08::T_SessionSeq>,
    f_source: crate::public_types::port_types_3c6919c1ca5e::T_SessionTitleSource,
    f_eventSeq: crate::brands::port_types_22a48cfd3f08::T_SessionSeq,
    f_updatedAt: f64,
}
#[derive(Clone)] pub struct T_SessionTitleSnapshot(std::rc::Rc<std::cell::RefCell<D_SessionTitleSnapshot>>);
impl T_SessionTitleSnapshot {
    pub fn new(f_title: crate::wire::WireText, f_messageSeqs: super::NativeArray<crate::brands::port_types_22a48cfd3f08::T_SessionSeq>, f_source: crate::public_types::port_types_3c6919c1ca5e::T_SessionTitleSource, f_eventSeq: crate::brands::port_types_22a48cfd3f08::T_SessionSeq, f_updatedAt: f64)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_SessionTitleSnapshot{identity: std::rc::Rc::new(()), f_title, f_messageSeqs, f_source, f_eventSeq, f_updatedAt})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_title(&self)->crate::wire::WireText{self.0.borrow().f_title.clone()}
    pub fn f_messageSeqs(&self)->super::NativeArray<crate::brands::port_types_22a48cfd3f08::T_SessionSeq>{self.0.borrow().f_messageSeqs.clone()}
    pub fn f_source(&self)->crate::public_types::port_types_3c6919c1ca5e::T_SessionTitleSource{self.0.borrow().f_source.clone()}
    pub fn f_eventSeq(&self)->crate::brands::port_types_22a48cfd3f08::T_SessionSeq{self.0.borrow().f_eventSeq.clone()}
    pub fn f_updatedAt(&self)->f64{self.0.borrow().f_updatedAt.clone()}
}
pub struct F_SessionTitleSnapshot {
    f_title: crate::wire::WireText,
    f_messageSeqs: super::FrozenArray<crate::brands::port_types_22a48cfd3f08::T_SessionSeq>,
    f_source: crate::public_types::port_types_3c6919c1ca5e::R_U_SessionTitleSource_0,
    f_eventSeq: crate::brands::port_types_22a48cfd3f08::T_SessionSeq,
    f_updatedAt: f64,
}
impl F_SessionTitleSnapshot {
    pub fn new(f_title: crate::wire::WireText, f_messageSeqs: super::FrozenArray<crate::brands::port_types_22a48cfd3f08::T_SessionSeq>, f_source: crate::public_types::port_types_3c6919c1ca5e::R_U_SessionTitleSource_0, f_eventSeq: crate::brands::port_types_22a48cfd3f08::T_SessionSeq, f_updatedAt: f64)->Self{Self{f_title, f_messageSeqs, f_source, f_eventSeq, f_updatedAt}}
    pub fn f_title(&self)->&crate::wire::WireText{&self.f_title}
    pub fn f_messageSeqs(&self)->&super::FrozenArray<crate::brands::port_types_22a48cfd3f08::T_SessionSeq>{&self.f_messageSeqs}
    pub fn f_source(&self)->&crate::public_types::port_types_3c6919c1ca5e::R_U_SessionTitleSource_0{&self.f_source}
    pub fn f_eventSeq(&self)->&crate::brands::port_types_22a48cfd3f08::T_SessionSeq{&self.f_eventSeq}
    pub fn f_updatedAt(&self)->&f64{&self.f_updatedAt}
}

struct B_N_SessionTitleSource_1 {
    identity: std::rc::Rc<()>,
    f_kind: crate::public_types::S_396d53fd8af63409410071f4d321cfa22ced882eec24f337a081314c60afd870,
}
#[derive(Clone)] pub struct N_SessionTitleSource_1(std::rc::Rc<std::cell::RefCell<B_N_SessionTitleSource_1>>);
impl N_SessionTitleSource_1 {
    pub fn new(f_kind: crate::public_types::S_396d53fd8af63409410071f4d321cfa22ced882eec24f337a081314c60afd870)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_SessionTitleSource_1{identity: std::rc::Rc::new(()), f_kind})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_kind(&self)->crate::public_types::S_396d53fd8af63409410071f4d321cfa22ced882eec24f337a081314c60afd870{self.0.borrow().f_kind.clone()}
}
pub struct Z_N_SessionTitleSource_1 {
    f_kind: crate::public_types::S_396d53fd8af63409410071f4d321cfa22ced882eec24f337a081314c60afd870,
}
impl Z_N_SessionTitleSource_1 {
    pub fn new(f_kind: crate::public_types::S_396d53fd8af63409410071f4d321cfa22ced882eec24f337a081314c60afd870)->Self{Self{f_kind}}
    pub fn f_kind(&self)->&crate::public_types::S_396d53fd8af63409410071f4d321cfa22ced882eec24f337a081314c60afd870{&self.f_kind}
}

struct B_N_SessionTitleSource_2 {
    identity: std::rc::Rc<()>,
    f_kind: crate::public_types::S_c245567cf1543faf6e731158a5b037020df179415e1ee41b736ec03b4c44eed1,
    f_provider: crate::brands::port_types_3c6919c1ca5e::T_SessionTitleProviderId,
    f_model: super::MaybeMissing<crate::public_types::port_types_3c6919c1ca5e::T_SessionTitleModelIdentity>,
}
#[derive(Clone)] pub struct N_SessionTitleSource_2(std::rc::Rc<std::cell::RefCell<B_N_SessionTitleSource_2>>);
impl N_SessionTitleSource_2 {
    pub fn new(f_kind: crate::public_types::S_c245567cf1543faf6e731158a5b037020df179415e1ee41b736ec03b4c44eed1, f_provider: crate::brands::port_types_3c6919c1ca5e::T_SessionTitleProviderId, f_model: super::MaybeMissing<crate::public_types::port_types_3c6919c1ca5e::T_SessionTitleModelIdentity>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_SessionTitleSource_2{identity: std::rc::Rc::new(()), f_kind, f_provider, f_model})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_kind(&self)->crate::public_types::S_c245567cf1543faf6e731158a5b037020df179415e1ee41b736ec03b4c44eed1{self.0.borrow().f_kind.clone()}
    pub fn f_provider(&self)->crate::brands::port_types_3c6919c1ca5e::T_SessionTitleProviderId{self.0.borrow().f_provider.clone()}
    pub fn f_model(&self)->super::MaybeMissing<crate::public_types::port_types_3c6919c1ca5e::T_SessionTitleModelIdentity>{self.0.borrow().f_model.clone()}
}
pub struct Z_N_SessionTitleSource_2 {
    f_kind: crate::public_types::S_c245567cf1543faf6e731158a5b037020df179415e1ee41b736ec03b4c44eed1,
    f_provider: crate::brands::port_types_3c6919c1ca5e::T_SessionTitleProviderId,
    f_model: super::MaybeMissing<super::Snapshot<crate::public_types::port_types_3c6919c1ca5e::F_SessionTitleModelIdentity>>,
}
impl Z_N_SessionTitleSource_2 {
    pub fn new(f_kind: crate::public_types::S_c245567cf1543faf6e731158a5b037020df179415e1ee41b736ec03b4c44eed1, f_provider: crate::brands::port_types_3c6919c1ca5e::T_SessionTitleProviderId, f_model: super::MaybeMissing<super::Snapshot<crate::public_types::port_types_3c6919c1ca5e::F_SessionTitleModelIdentity>>)->Self{Self{f_kind, f_provider, f_model}}
    pub fn f_kind(&self)->&crate::public_types::S_c245567cf1543faf6e731158a5b037020df179415e1ee41b736ec03b4c44eed1{&self.f_kind}
    pub fn f_provider(&self)->&crate::brands::port_types_3c6919c1ca5e::T_SessionTitleProviderId{&self.f_provider}
    pub fn f_model(&self)->&super::MaybeMissing<super::Snapshot<crate::public_types::port_types_3c6919c1ca5e::F_SessionTitleModelIdentity>>{&self.f_model}
}

struct B_N_SessionTitleSource_3 {
    identity: std::rc::Rc<()>,
    f_kind: crate::public_types::S_cec35d191f4a2ca2e8d72e0d763c69a3ab0876b05292f7accca6d7511ab9baf0,
}
#[derive(Clone)] pub struct N_SessionTitleSource_3(std::rc::Rc<std::cell::RefCell<B_N_SessionTitleSource_3>>);
impl N_SessionTitleSource_3 {
    pub fn new(f_kind: crate::public_types::S_cec35d191f4a2ca2e8d72e0d763c69a3ab0876b05292f7accca6d7511ab9baf0)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_SessionTitleSource_3{identity: std::rc::Rc::new(()), f_kind})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_kind(&self)->crate::public_types::S_cec35d191f4a2ca2e8d72e0d763c69a3ab0876b05292f7accca6d7511ab9baf0{self.0.borrow().f_kind.clone()}
}
pub struct Z_N_SessionTitleSource_3 {
    f_kind: crate::public_types::S_cec35d191f4a2ca2e8d72e0d763c69a3ab0876b05292f7accca6d7511ab9baf0,
}
impl Z_N_SessionTitleSource_3 {
    pub fn new(f_kind: crate::public_types::S_cec35d191f4a2ca2e8d72e0d763c69a3ab0876b05292f7accca6d7511ab9baf0)->Self{Self{f_kind}}
    pub fn f_kind(&self)->&crate::public_types::S_cec35d191f4a2ca2e8d72e0d763c69a3ab0876b05292f7accca6d7511ab9baf0{&self.f_kind}
}

#[derive(Clone)] pub enum U_SessionTitleSource_0 { V0(crate::public_types::port_types_3c6919c1ca5e::N_SessionTitleSource_1), V1(crate::public_types::port_types_3c6919c1ca5e::N_SessionTitleSource_2), V2(crate::public_types::port_types_3c6919c1ca5e::N_SessionTitleSource_3) }

pub enum R_U_SessionTitleSource_0 { V0(super::Snapshot<crate::public_types::port_types_3c6919c1ca5e::Z_N_SessionTitleSource_1>), V1(super::Snapshot<crate::public_types::port_types_3c6919c1ca5e::Z_N_SessionTitleSource_2>), V2(super::Snapshot<crate::public_types::port_types_3c6919c1ca5e::Z_N_SessionTitleSource_3>) }

pub type T_SessionTitleSource = crate::public_types::port_types_3c6919c1ca5e::U_SessionTitleSource_0;

struct D_SessionTitleModelIdentity {
    identity: std::rc::Rc<()>,
    f_provider: crate::wire::WireText,
    f_model: crate::wire::WireText,
}
#[derive(Clone)] pub struct T_SessionTitleModelIdentity(std::rc::Rc<std::cell::RefCell<D_SessionTitleModelIdentity>>);
impl T_SessionTitleModelIdentity {
    pub fn new(f_provider: crate::wire::WireText, f_model: crate::wire::WireText)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_SessionTitleModelIdentity{identity: std::rc::Rc::new(()), f_provider, f_model})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_provider(&self)->crate::wire::WireText{self.0.borrow().f_provider.clone()}
    pub fn f_model(&self)->crate::wire::WireText{self.0.borrow().f_model.clone()}
}
pub struct F_SessionTitleModelIdentity {
    f_provider: crate::wire::WireText,
    f_model: crate::wire::WireText,
}
impl F_SessionTitleModelIdentity {
    pub fn new(f_provider: crate::wire::WireText, f_model: crate::wire::WireText)->Self{Self{f_provider, f_model}}
    pub fn f_provider(&self)->&crate::wire::WireText{&self.f_provider}
    pub fn f_model(&self)->&crate::wire::WireText{&self.f_model}
}

struct D_SessionTitleEventData {
    identity: std::rc::Rc<()>,
    f_title: crate::wire::WireText,
    f_messageSeqs: super::NativeArray<crate::brands::port_types_22a48cfd3f08::T_SessionSeq>,
    f_source: crate::public_types::port_types_3c6919c1ca5e::T_SessionTitleSource,
}
#[derive(Clone)] pub struct T_SessionTitleEventData(std::rc::Rc<std::cell::RefCell<D_SessionTitleEventData>>);
impl T_SessionTitleEventData {
    pub fn new(f_title: crate::wire::WireText, f_messageSeqs: super::NativeArray<crate::brands::port_types_22a48cfd3f08::T_SessionSeq>, f_source: crate::public_types::port_types_3c6919c1ca5e::T_SessionTitleSource)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_SessionTitleEventData{identity: std::rc::Rc::new(()), f_title, f_messageSeqs, f_source})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_title(&self)->crate::wire::WireText{self.0.borrow().f_title.clone()}
    pub fn f_messageSeqs(&self)->super::NativeArray<crate::brands::port_types_22a48cfd3f08::T_SessionSeq>{self.0.borrow().f_messageSeqs.clone()}
    pub fn f_source(&self)->crate::public_types::port_types_3c6919c1ca5e::T_SessionTitleSource{self.0.borrow().f_source.clone()}
}
pub struct F_SessionTitleEventData {
    f_title: crate::wire::WireText,
    f_messageSeqs: super::FrozenArray<crate::brands::port_types_22a48cfd3f08::T_SessionSeq>,
    f_source: crate::public_types::port_types_3c6919c1ca5e::R_U_SessionTitleSource_0,
}
impl F_SessionTitleEventData {
    pub fn new(f_title: crate::wire::WireText, f_messageSeqs: super::FrozenArray<crate::brands::port_types_22a48cfd3f08::T_SessionSeq>, f_source: crate::public_types::port_types_3c6919c1ca5e::R_U_SessionTitleSource_0)->Self{Self{f_title, f_messageSeqs, f_source}}
    pub fn f_title(&self)->&crate::wire::WireText{&self.f_title}
    pub fn f_messageSeqs(&self)->&super::FrozenArray<crate::brands::port_types_22a48cfd3f08::T_SessionSeq>{&self.f_messageSeqs}
    pub fn f_source(&self)->&crate::public_types::port_types_3c6919c1ca5e::R_U_SessionTitleSource_0{&self.f_source}
}

pub type T_TitleProjection = crate::public_types::port_types_3c6919c1ca5e::T_SessionTitleSnapshot;

struct D_SessionTitleUserMessage {
    identity: std::rc::Rc<()>,
    f_seq: crate::brands::port_types_22a48cfd3f08::T_SessionSeq,
    f_text: crate::wire::WireText,
}
#[derive(Clone)] pub struct T_SessionTitleUserMessage(std::rc::Rc<std::cell::RefCell<D_SessionTitleUserMessage>>);
impl T_SessionTitleUserMessage {
    pub fn new(f_seq: crate::brands::port_types_22a48cfd3f08::T_SessionSeq, f_text: crate::wire::WireText)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_SessionTitleUserMessage{identity: std::rc::Rc::new(()), f_seq, f_text})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_seq(&self)->crate::brands::port_types_22a48cfd3f08::T_SessionSeq{self.0.borrow().f_seq.clone()}
    pub fn f_text(&self)->crate::wire::WireText{self.0.borrow().f_text.clone()}
}
pub struct F_SessionTitleUserMessage {
    f_seq: crate::brands::port_types_22a48cfd3f08::T_SessionSeq,
    f_text: crate::wire::WireText,
}
impl F_SessionTitleUserMessage {
    pub fn new(f_seq: crate::brands::port_types_22a48cfd3f08::T_SessionSeq, f_text: crate::wire::WireText)->Self{Self{f_seq, f_text}}
    pub fn f_seq(&self)->&crate::brands::port_types_22a48cfd3f08::T_SessionSeq{&self.f_seq}
    pub fn f_text(&self)->&crate::wire::WireText{&self.f_text}
}

struct D_TitleInputState {
    identity: std::rc::Rc<()>,
    f_first: super::Nullable<crate::public_types::port_types_3c6919c1ca5e::T_SessionTitleUserMessage>,
    f_count: f64,
    f_lastSeq: crate::public_types::port_types_22a48cfd3f08::T_OptionalSessionSeq,
}
#[derive(Clone)] pub struct T_TitleInputState(std::rc::Rc<std::cell::RefCell<D_TitleInputState>>);
impl T_TitleInputState {
    pub fn new(f_first: super::Nullable<crate::public_types::port_types_3c6919c1ca5e::T_SessionTitleUserMessage>, f_count: f64, f_lastSeq: crate::public_types::port_types_22a48cfd3f08::T_OptionalSessionSeq)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_TitleInputState{identity: std::rc::Rc::new(()), f_first, f_count, f_lastSeq})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_first(&self)->super::Nullable<crate::public_types::port_types_3c6919c1ca5e::T_SessionTitleUserMessage>{self.0.borrow().f_first.clone()}
    pub fn f_count(&self)->f64{self.0.borrow().f_count.clone()}
    pub fn f_lastSeq(&self)->crate::public_types::port_types_22a48cfd3f08::T_OptionalSessionSeq{self.0.borrow().f_lastSeq.clone()}
}
pub struct F_TitleInputState {
    f_first: super::Nullable<super::Snapshot<crate::public_types::port_types_3c6919c1ca5e::F_SessionTitleUserMessage>>,
    f_count: f64,
    f_lastSeq: super::Nullable<crate::brands::port_types_22a48cfd3f08::T_SessionSeq>,
}
impl F_TitleInputState {
    pub fn new(f_first: super::Nullable<super::Snapshot<crate::public_types::port_types_3c6919c1ca5e::F_SessionTitleUserMessage>>, f_count: f64, f_lastSeq: super::Nullable<crate::brands::port_types_22a48cfd3f08::T_SessionSeq>)->Self{Self{f_first, f_count, f_lastSeq}}
    pub fn f_first(&self)->&super::Nullable<super::Snapshot<crate::public_types::port_types_3c6919c1ca5e::F_SessionTitleUserMessage>>{&self.f_first}
    pub fn f_count(&self)->&f64{&self.f_count}
    pub fn f_lastSeq(&self)->&super::Nullable<crate::brands::port_types_22a48cfd3f08::T_SessionSeq>{&self.f_lastSeq}
}


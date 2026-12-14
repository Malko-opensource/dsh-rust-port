#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_GoalRef {
    identity: std::rc::Rc<()>,
    f_id: crate::brands::port_types_74a68c3e5545::T_GoalId,
    f_revision: f64,
}
#[derive(Clone)] pub struct T_GoalRef(std::rc::Rc<std::cell::RefCell<D_GoalRef>>);
impl T_GoalRef {
    pub fn new(f_id: crate::brands::port_types_74a68c3e5545::T_GoalId, f_revision: f64)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_GoalRef{identity: std::rc::Rc::new(()), f_id, f_revision})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_id(&self)->crate::brands::port_types_74a68c3e5545::T_GoalId{self.0.borrow().f_id.clone()}
    pub fn f_revision(&self)->f64{self.0.borrow().f_revision.clone()}
}
pub struct F_GoalRef {
    f_id: crate::brands::port_types_74a68c3e5545::T_GoalId,
    f_revision: f64,
}
impl F_GoalRef {
    pub fn new(f_id: crate::brands::port_types_74a68c3e5545::T_GoalId, f_revision: f64)->Self{Self{f_id, f_revision}}
    pub fn f_id(&self)->&crate::brands::port_types_74a68c3e5545::T_GoalId{&self.f_id}
    pub fn f_revision(&self)->&f64{&self.f_revision}
}

struct D_CreateGoalRequest {
    identity: std::rc::Rc<()>,
    f_objective: crate::wire::WireText,
    f_maxGoalRounds: super::MaybeMissing<f64>,
}
#[derive(Clone)] pub struct T_CreateGoalRequest(std::rc::Rc<std::cell::RefCell<D_CreateGoalRequest>>);
impl T_CreateGoalRequest {
    pub fn new(f_objective: crate::wire::WireText, f_maxGoalRounds: super::MaybeMissing<f64>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_CreateGoalRequest{identity: std::rc::Rc::new(()), f_objective, f_maxGoalRounds})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_objective(&self)->crate::wire::WireText{self.0.borrow().f_objective.clone()}
    pub fn f_maxGoalRounds(&self)->super::MaybeMissing<f64>{self.0.borrow().f_maxGoalRounds.clone()}
}
pub struct F_CreateGoalRequest {
    f_objective: crate::wire::WireText,
    f_maxGoalRounds: super::MaybeMissing<f64>,
}
impl F_CreateGoalRequest {
    pub fn new(f_objective: crate::wire::WireText, f_maxGoalRounds: super::MaybeMissing<f64>)->Self{Self{f_objective, f_maxGoalRounds}}
    pub fn f_objective(&self)->&crate::wire::WireText{&self.f_objective}
    pub fn f_maxGoalRounds(&self)->&super::MaybeMissing<f64>{&self.f_maxGoalRounds}
}

struct D_CreateGoalResult {
    identity: std::rc::Rc<()>,
    f_ref: crate::public_types::port_types_74a68c3e5545::T_GoalRef,
}
#[derive(Clone)] pub struct T_CreateGoalResult(std::rc::Rc<std::cell::RefCell<D_CreateGoalResult>>);
impl T_CreateGoalResult {
    pub fn new(f_ref: crate::public_types::port_types_74a68c3e5545::T_GoalRef)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_CreateGoalResult{identity: std::rc::Rc::new(()), f_ref})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_ref(&self)->crate::public_types::port_types_74a68c3e5545::T_GoalRef{self.0.borrow().f_ref.clone()}
}
pub struct F_CreateGoalResult {
    f_ref: super::Snapshot<crate::public_types::port_types_74a68c3e5545::F_GoalRef>,
}
impl F_CreateGoalResult {
    pub fn new(f_ref: super::Snapshot<crate::public_types::port_types_74a68c3e5545::F_GoalRef>)->Self{Self{f_ref}}
    pub fn f_ref(&self)->&super::Snapshot<crate::public_types::port_types_74a68c3e5545::F_GoalRef>{&self.f_ref}
}

struct D_EditGoalRequest {
    identity: std::rc::Rc<()>,
    f_objective: super::MaybeMissing<crate::wire::WireText>,
    f_maxGoalRounds: super::MaybeMissing<f64>,
}
#[derive(Clone)] pub struct T_EditGoalRequest(std::rc::Rc<std::cell::RefCell<D_EditGoalRequest>>);
impl T_EditGoalRequest {
    pub fn new(f_objective: super::MaybeMissing<crate::wire::WireText>, f_maxGoalRounds: super::MaybeMissing<f64>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_EditGoalRequest{identity: std::rc::Rc::new(()), f_objective, f_maxGoalRounds})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_objective(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_objective.clone()}
    pub fn f_maxGoalRounds(&self)->super::MaybeMissing<f64>{self.0.borrow().f_maxGoalRounds.clone()}
}
pub struct F_EditGoalRequest {
    f_objective: super::MaybeMissing<crate::wire::WireText>,
    f_maxGoalRounds: super::MaybeMissing<f64>,
}
impl F_EditGoalRequest {
    pub fn new(f_objective: super::MaybeMissing<crate::wire::WireText>, f_maxGoalRounds: super::MaybeMissing<f64>)->Self{Self{f_objective, f_maxGoalRounds}}
    pub fn f_objective(&self)->&super::MaybeMissing<crate::wire::WireText>{&self.f_objective}
    pub fn f_maxGoalRounds(&self)->&super::MaybeMissing<f64>{&self.f_maxGoalRounds}
}

struct D_GoalBlockReason {
    identity: std::rc::Rc<()>,
    f_code: crate::wire::WireText,
    f_message: crate::wire::WireText,
}
#[derive(Clone)] pub struct T_GoalBlockReason(std::rc::Rc<std::cell::RefCell<D_GoalBlockReason>>);
impl T_GoalBlockReason {
    pub fn new(f_code: crate::wire::WireText, f_message: crate::wire::WireText)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_GoalBlockReason{identity: std::rc::Rc::new(()), f_code, f_message})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_code(&self)->crate::wire::WireText{self.0.borrow().f_code.clone()}
    pub fn f_message(&self)->crate::wire::WireText{self.0.borrow().f_message.clone()}
}
pub struct F_GoalBlockReason {
    f_code: crate::wire::WireText,
    f_message: crate::wire::WireText,
}
impl F_GoalBlockReason {
    pub fn new(f_code: crate::wire::WireText, f_message: crate::wire::WireText)->Self{Self{f_code, f_message}}
    pub fn f_code(&self)->&crate::wire::WireText{&self.f_code}
    pub fn f_message(&self)->&crate::wire::WireText{&self.f_message}
}

struct D_GoalSnapshot {
    identity: std::rc::Rc<()>,
    f_id: crate::brands::port_types_74a68c3e5545::T_GoalId,
    f_revision: f64,
    f_objective: crate::wire::WireText,
    f_phase: crate::contracts::port_types_74a68c3e5545::T_GoalPhase,
    f_blockedReason: super::MaybeMissing<crate::public_types::port_types_74a68c3e5545::T_GoalBlockReason>,
    f_maxGoalRounds: f64,
}
#[derive(Clone)] pub struct T_GoalSnapshot(std::rc::Rc<std::cell::RefCell<D_GoalSnapshot>>);
impl T_GoalSnapshot {
    pub fn new(f_id: crate::brands::port_types_74a68c3e5545::T_GoalId, f_revision: f64, f_objective: crate::wire::WireText, f_phase: crate::contracts::port_types_74a68c3e5545::T_GoalPhase, f_blockedReason: super::MaybeMissing<crate::public_types::port_types_74a68c3e5545::T_GoalBlockReason>, f_maxGoalRounds: f64)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_GoalSnapshot{identity: std::rc::Rc::new(()), f_id, f_revision, f_objective, f_phase, f_blockedReason, f_maxGoalRounds})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_id(&self)->crate::brands::port_types_74a68c3e5545::T_GoalId{self.0.borrow().f_id.clone()}
    pub fn f_revision(&self)->f64{self.0.borrow().f_revision.clone()}
    pub fn f_objective(&self)->crate::wire::WireText{self.0.borrow().f_objective.clone()}
    pub fn f_phase(&self)->crate::contracts::port_types_74a68c3e5545::T_GoalPhase{self.0.borrow().f_phase.clone()}
    pub fn f_blockedReason(&self)->super::MaybeMissing<crate::public_types::port_types_74a68c3e5545::T_GoalBlockReason>{self.0.borrow().f_blockedReason.clone()}
    pub fn f_maxGoalRounds(&self)->f64{self.0.borrow().f_maxGoalRounds.clone()}
}
pub struct F_GoalSnapshot {
    f_id: crate::brands::port_types_74a68c3e5545::T_GoalId,
    f_revision: f64,
    f_objective: crate::wire::WireText,
    f_phase: crate::contracts::port_types_74a68c3e5545::T_GoalPhase,
    f_blockedReason: super::MaybeMissing<super::Snapshot<crate::public_types::port_types_74a68c3e5545::F_GoalBlockReason>>,
    f_maxGoalRounds: f64,
}
impl F_GoalSnapshot {
    pub fn new(f_id: crate::brands::port_types_74a68c3e5545::T_GoalId, f_revision: f64, f_objective: crate::wire::WireText, f_phase: crate::contracts::port_types_74a68c3e5545::T_GoalPhase, f_blockedReason: super::MaybeMissing<super::Snapshot<crate::public_types::port_types_74a68c3e5545::F_GoalBlockReason>>, f_maxGoalRounds: f64)->Self{Self{f_id, f_revision, f_objective, f_phase, f_blockedReason, f_maxGoalRounds}}
    pub fn f_id(&self)->&crate::brands::port_types_74a68c3e5545::T_GoalId{&self.f_id}
    pub fn f_revision(&self)->&f64{&self.f_revision}
    pub fn f_objective(&self)->&crate::wire::WireText{&self.f_objective}
    pub fn f_phase(&self)->&crate::contracts::port_types_74a68c3e5545::T_GoalPhase{&self.f_phase}
    pub fn f_blockedReason(&self)->&super::MaybeMissing<super::Snapshot<crate::public_types::port_types_74a68c3e5545::F_GoalBlockReason>>{&self.f_blockedReason}
    pub fn f_maxGoalRounds(&self)->&f64{&self.f_maxGoalRounds}
}

struct B_N_GoalActivationChanged_0 {
    identity: std::rc::Rc<()>,
    f_id: crate::brands::port_types_74a68c3e5545::T_GoalId,
    f_revision: f64,
    f_activation: crate::contracts::port_types_74a68c3e5545::T_GoalActivation,
}
#[derive(Clone)] pub struct N_GoalActivationChanged_0(std::rc::Rc<std::cell::RefCell<B_N_GoalActivationChanged_0>>);
impl N_GoalActivationChanged_0 {
    pub fn new(f_id: crate::brands::port_types_74a68c3e5545::T_GoalId, f_revision: f64, f_activation: crate::contracts::port_types_74a68c3e5545::T_GoalActivation)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_GoalActivationChanged_0{identity: std::rc::Rc::new(()), f_id, f_revision, f_activation})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_id(&self)->crate::brands::port_types_74a68c3e5545::T_GoalId{self.0.borrow().f_id.clone()}
    pub fn f_revision(&self)->f64{self.0.borrow().f_revision.clone()}
    pub fn f_activation(&self)->crate::contracts::port_types_74a68c3e5545::T_GoalActivation{self.0.borrow().f_activation.clone()}
}
pub struct Z_N_GoalActivationChanged_0 {
    f_id: crate::brands::port_types_74a68c3e5545::T_GoalId,
    f_revision: f64,
    f_activation: crate::contracts::port_types_74a68c3e5545::T_GoalActivation,
}
impl Z_N_GoalActivationChanged_0 {
    pub fn new(f_id: crate::brands::port_types_74a68c3e5545::T_GoalId, f_revision: f64, f_activation: crate::contracts::port_types_74a68c3e5545::T_GoalActivation)->Self{Self{f_id, f_revision, f_activation}}
    pub fn f_id(&self)->&crate::brands::port_types_74a68c3e5545::T_GoalId{&self.f_id}
    pub fn f_revision(&self)->&f64{&self.f_revision}
    pub fn f_activation(&self)->&crate::contracts::port_types_74a68c3e5545::T_GoalActivation{&self.f_activation}
}

struct D_GoalActivationChanged {
    identity: std::rc::Rc<()>,
    f_sessionId: crate::brands::port_types_22a48cfd3f08::T_SessionId,
    f_goal: super::MaybeMissing<crate::public_types::port_types_74a68c3e5545::N_GoalActivationChanged_0>,
}
#[derive(Clone)] pub struct T_GoalActivationChanged(std::rc::Rc<std::cell::RefCell<D_GoalActivationChanged>>);
impl T_GoalActivationChanged {
    pub fn new(f_sessionId: crate::brands::port_types_22a48cfd3f08::T_SessionId, f_goal: super::MaybeMissing<crate::public_types::port_types_74a68c3e5545::N_GoalActivationChanged_0>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_GoalActivationChanged{identity: std::rc::Rc::new(()), f_sessionId, f_goal})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_sessionId(&self)->crate::brands::port_types_22a48cfd3f08::T_SessionId{self.0.borrow().f_sessionId.clone()}
    pub fn f_goal(&self)->super::MaybeMissing<crate::public_types::port_types_74a68c3e5545::N_GoalActivationChanged_0>{self.0.borrow().f_goal.clone()}
}
pub struct F_GoalActivationChanged {
    f_sessionId: crate::brands::port_types_22a48cfd3f08::T_SessionId,
    f_goal: super::MaybeMissing<super::Snapshot<crate::public_types::port_types_74a68c3e5545::Z_N_GoalActivationChanged_0>>,
}
impl F_GoalActivationChanged {
    pub fn new(f_sessionId: crate::brands::port_types_22a48cfd3f08::T_SessionId, f_goal: super::MaybeMissing<super::Snapshot<crate::public_types::port_types_74a68c3e5545::Z_N_GoalActivationChanged_0>>)->Self{Self{f_sessionId, f_goal}}
    pub fn f_sessionId(&self)->&crate::brands::port_types_22a48cfd3f08::T_SessionId{&self.f_sessionId}
    pub fn f_goal(&self)->&super::MaybeMissing<super::Snapshot<crate::public_types::port_types_74a68c3e5545::Z_N_GoalActivationChanged_0>>{&self.f_goal}
}

struct D_GoalView {
    identity: std::rc::Rc<()>,
    f_id: crate::brands::port_types_74a68c3e5545::T_GoalId,
    f_revision: f64,
    f_objective: crate::wire::WireText,
    f_phase: crate::contracts::port_types_74a68c3e5545::T_GoalPhase,
    f_blockedReason: super::MaybeMissing<crate::public_types::port_types_74a68c3e5545::T_GoalBlockReason>,
    f_maxGoalRounds: f64,
    f_roundsStarted: f64,
    f_createdAt: f64,
    f_updatedAt: f64,
    f_activation: crate::contracts::port_types_74a68c3e5545::T_GoalActivation,
}
#[derive(Clone)] pub struct T_GoalView(std::rc::Rc<std::cell::RefCell<D_GoalView>>);
impl T_GoalView {
    pub fn new(f_id: crate::brands::port_types_74a68c3e5545::T_GoalId, f_revision: f64, f_objective: crate::wire::WireText, f_phase: crate::contracts::port_types_74a68c3e5545::T_GoalPhase, f_blockedReason: super::MaybeMissing<crate::public_types::port_types_74a68c3e5545::T_GoalBlockReason>, f_maxGoalRounds: f64, f_roundsStarted: f64, f_createdAt: f64, f_updatedAt: f64, f_activation: crate::contracts::port_types_74a68c3e5545::T_GoalActivation)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_GoalView{identity: std::rc::Rc::new(()), f_id, f_revision, f_objective, f_phase, f_blockedReason, f_maxGoalRounds, f_roundsStarted, f_createdAt, f_updatedAt, f_activation})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_id(&self)->crate::brands::port_types_74a68c3e5545::T_GoalId{self.0.borrow().f_id.clone()}
    pub fn f_revision(&self)->f64{self.0.borrow().f_revision.clone()}
    pub fn f_objective(&self)->crate::wire::WireText{self.0.borrow().f_objective.clone()}
    pub fn f_phase(&self)->crate::contracts::port_types_74a68c3e5545::T_GoalPhase{self.0.borrow().f_phase.clone()}
    pub fn f_blockedReason(&self)->super::MaybeMissing<crate::public_types::port_types_74a68c3e5545::T_GoalBlockReason>{self.0.borrow().f_blockedReason.clone()}
    pub fn f_maxGoalRounds(&self)->f64{self.0.borrow().f_maxGoalRounds.clone()}
    pub fn f_roundsStarted(&self)->f64{self.0.borrow().f_roundsStarted.clone()}
    pub fn f_createdAt(&self)->f64{self.0.borrow().f_createdAt.clone()}
    pub fn f_updatedAt(&self)->f64{self.0.borrow().f_updatedAt.clone()}
    pub fn f_activation(&self)->crate::contracts::port_types_74a68c3e5545::T_GoalActivation{self.0.borrow().f_activation.clone()}
}
pub struct F_GoalView {
    f_id: crate::brands::port_types_74a68c3e5545::T_GoalId,
    f_revision: f64,
    f_objective: crate::wire::WireText,
    f_phase: crate::contracts::port_types_74a68c3e5545::T_GoalPhase,
    f_blockedReason: super::MaybeMissing<super::Snapshot<crate::public_types::port_types_74a68c3e5545::F_GoalBlockReason>>,
    f_maxGoalRounds: f64,
    f_roundsStarted: f64,
    f_createdAt: f64,
    f_updatedAt: f64,
    f_activation: crate::contracts::port_types_74a68c3e5545::T_GoalActivation,
}
impl F_GoalView {
    pub fn new(f_id: crate::brands::port_types_74a68c3e5545::T_GoalId, f_revision: f64, f_objective: crate::wire::WireText, f_phase: crate::contracts::port_types_74a68c3e5545::T_GoalPhase, f_blockedReason: super::MaybeMissing<super::Snapshot<crate::public_types::port_types_74a68c3e5545::F_GoalBlockReason>>, f_maxGoalRounds: f64, f_roundsStarted: f64, f_createdAt: f64, f_updatedAt: f64, f_activation: crate::contracts::port_types_74a68c3e5545::T_GoalActivation)->Self{Self{f_id, f_revision, f_objective, f_phase, f_blockedReason, f_maxGoalRounds, f_roundsStarted, f_createdAt, f_updatedAt, f_activation}}
    pub fn f_id(&self)->&crate::brands::port_types_74a68c3e5545::T_GoalId{&self.f_id}
    pub fn f_revision(&self)->&f64{&self.f_revision}
    pub fn f_objective(&self)->&crate::wire::WireText{&self.f_objective}
    pub fn f_phase(&self)->&crate::contracts::port_types_74a68c3e5545::T_GoalPhase{&self.f_phase}
    pub fn f_blockedReason(&self)->&super::MaybeMissing<super::Snapshot<crate::public_types::port_types_74a68c3e5545::F_GoalBlockReason>>{&self.f_blockedReason}
    pub fn f_maxGoalRounds(&self)->&f64{&self.f_maxGoalRounds}
    pub fn f_roundsStarted(&self)->&f64{&self.f_roundsStarted}
    pub fn f_createdAt(&self)->&f64{&self.f_createdAt}
    pub fn f_updatedAt(&self)->&f64{&self.f_updatedAt}
    pub fn f_activation(&self)->&crate::contracts::port_types_74a68c3e5545::T_GoalActivation{&self.f_activation}
}

struct D_GoalProjection {
    identity: std::rc::Rc<()>,
    f_goal: crate::public_types::port_types_74a68c3e5545::T_GoalSnapshot,
    f_roundsStarted: f64,
    f_createdAt: f64,
    f_updatedAt: f64,
}
#[derive(Clone)] pub struct T_GoalProjection(std::rc::Rc<std::cell::RefCell<D_GoalProjection>>);
impl T_GoalProjection {
    pub fn new(f_goal: crate::public_types::port_types_74a68c3e5545::T_GoalSnapshot, f_roundsStarted: f64, f_createdAt: f64, f_updatedAt: f64)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_GoalProjection{identity: std::rc::Rc::new(()), f_goal, f_roundsStarted, f_createdAt, f_updatedAt})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_goal(&self)->crate::public_types::port_types_74a68c3e5545::T_GoalSnapshot{self.0.borrow().f_goal.clone()}
    pub fn f_roundsStarted(&self)->f64{self.0.borrow().f_roundsStarted.clone()}
    pub fn f_createdAt(&self)->f64{self.0.borrow().f_createdAt.clone()}
    pub fn f_updatedAt(&self)->f64{self.0.borrow().f_updatedAt.clone()}
}
pub struct F_GoalProjection {
    f_goal: super::Snapshot<crate::public_types::port_types_74a68c3e5545::F_GoalSnapshot>,
    f_roundsStarted: f64,
    f_createdAt: f64,
    f_updatedAt: f64,
}
impl F_GoalProjection {
    pub fn new(f_goal: super::Snapshot<crate::public_types::port_types_74a68c3e5545::F_GoalSnapshot>, f_roundsStarted: f64, f_createdAt: f64, f_updatedAt: f64)->Self{Self{f_goal, f_roundsStarted, f_createdAt, f_updatedAt}}
    pub fn f_goal(&self)->&super::Snapshot<crate::public_types::port_types_74a68c3e5545::F_GoalSnapshot>{&self.f_goal}
    pub fn f_roundsStarted(&self)->&f64{&self.f_roundsStarted}
    pub fn f_createdAt(&self)->&f64{&self.f_createdAt}
    pub fn f_updatedAt(&self)->&f64{&self.f_updatedAt}
}

struct D_GoalProjectionState {
    identity: std::rc::Rc<()>,
    f_current: super::Nullable<crate::public_types::port_types_74a68c3e5545::T_GoalProjection>,
    f_seenGoalIds: super::NativeArray<crate::brands::port_types_74a68c3e5545::T_GoalId>,
    f_failure: super::Nullable<crate::wire::WireText>,
}
#[derive(Clone)] pub struct T_GoalProjectionState(std::rc::Rc<std::cell::RefCell<D_GoalProjectionState>>);
impl T_GoalProjectionState {
    pub fn new(f_current: super::Nullable<crate::public_types::port_types_74a68c3e5545::T_GoalProjection>, f_seenGoalIds: super::NativeArray<crate::brands::port_types_74a68c3e5545::T_GoalId>, f_failure: super::Nullable<crate::wire::WireText>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_GoalProjectionState{identity: std::rc::Rc::new(()), f_current, f_seenGoalIds, f_failure})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_current(&self)->super::Nullable<crate::public_types::port_types_74a68c3e5545::T_GoalProjection>{self.0.borrow().f_current.clone()}
    pub fn f_seenGoalIds(&self)->super::NativeArray<crate::brands::port_types_74a68c3e5545::T_GoalId>{self.0.borrow().f_seenGoalIds.clone()}
    pub fn f_failure(&self)->super::Nullable<crate::wire::WireText>{self.0.borrow().f_failure.clone()}
}
pub struct F_GoalProjectionState {
    f_current: super::Nullable<super::Snapshot<crate::public_types::port_types_74a68c3e5545::F_GoalProjection>>,
    f_seenGoalIds: super::FrozenArray<crate::brands::port_types_74a68c3e5545::T_GoalId>,
    f_failure: super::Nullable<crate::wire::WireText>,
}
impl F_GoalProjectionState {
    pub fn new(f_current: super::Nullable<super::Snapshot<crate::public_types::port_types_74a68c3e5545::F_GoalProjection>>, f_seenGoalIds: super::FrozenArray<crate::brands::port_types_74a68c3e5545::T_GoalId>, f_failure: super::Nullable<crate::wire::WireText>)->Self{Self{f_current, f_seenGoalIds, f_failure}}
    pub fn f_current(&self)->&super::Nullable<super::Snapshot<crate::public_types::port_types_74a68c3e5545::F_GoalProjection>>{&self.f_current}
    pub fn f_seenGoalIds(&self)->&super::FrozenArray<crate::brands::port_types_74a68c3e5545::T_GoalId>{&self.f_seenGoalIds}
    pub fn f_failure(&self)->&super::Nullable<crate::wire::WireText>{&self.f_failure}
}


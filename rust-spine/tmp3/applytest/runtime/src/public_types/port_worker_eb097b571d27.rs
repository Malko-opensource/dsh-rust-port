#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct B_N_WorkspaceWorkerResponse_1 {
    identity: std::rc::Rc<()>,
    f_kind: crate::public_types::S_03414a06b8cf657f6b1b4a220690030decf899eebf8963c55a2f4531ea1e3294,
    f_artifacts: super::ReadonlyArray<crate::public_types::port_workspace_a513283786b3::T_WorkspaceEmitResult>,
}
#[derive(Clone)] pub struct N_WorkspaceWorkerResponse_1(std::rc::Rc<std::cell::RefCell<B_N_WorkspaceWorkerResponse_1>>);
impl N_WorkspaceWorkerResponse_1 {
    pub fn new(f_kind: crate::public_types::S_03414a06b8cf657f6b1b4a220690030decf899eebf8963c55a2f4531ea1e3294, f_artifacts: super::ReadonlyArray<crate::public_types::port_workspace_a513283786b3::T_WorkspaceEmitResult>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_WorkspaceWorkerResponse_1{identity: std::rc::Rc::new(()), f_kind, f_artifacts})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_kind(&self)->crate::public_types::S_03414a06b8cf657f6b1b4a220690030decf899eebf8963c55a2f4531ea1e3294{self.0.borrow().f_kind.clone()}
    pub fn f_artifacts(&self)->super::ReadonlyArray<crate::public_types::port_workspace_a513283786b3::T_WorkspaceEmitResult>{self.0.borrow().f_artifacts.clone()}
}
pub struct Z_N_WorkspaceWorkerResponse_1 {
    f_kind: crate::public_types::S_03414a06b8cf657f6b1b4a220690030decf899eebf8963c55a2f4531ea1e3294,
    f_artifacts: super::FrozenArray<super::Snapshot<crate::public_types::port_workspace_a513283786b3::F_WorkspaceEmitResult>>,
}
impl Z_N_WorkspaceWorkerResponse_1 {
    pub fn new(f_kind: crate::public_types::S_03414a06b8cf657f6b1b4a220690030decf899eebf8963c55a2f4531ea1e3294, f_artifacts: super::FrozenArray<super::Snapshot<crate::public_types::port_workspace_a513283786b3::F_WorkspaceEmitResult>>)->Self{Self{f_kind, f_artifacts}}
    pub fn f_kind(&self)->&crate::public_types::S_03414a06b8cf657f6b1b4a220690030decf899eebf8963c55a2f4531ea1e3294{&self.f_kind}
    pub fn f_artifacts(&self)->&super::FrozenArray<super::Snapshot<crate::public_types::port_workspace_a513283786b3::F_WorkspaceEmitResult>>{&self.f_artifacts}
}

struct B_N_WorkspaceWorkerResponse_2 {
    identity: std::rc::Rc<()>,
    f_kind: crate::public_types::S_a4e45d39032fc9551f62524186896e0dfeedd8c050807c79f9b1c0e265e403e6,
    f_name: crate::wire::WireText,
    f_message: crate::wire::WireText,
    f_stack: super::MaybeMissing<crate::wire::WireText>,
}
#[derive(Clone)] pub struct N_WorkspaceWorkerResponse_2(std::rc::Rc<std::cell::RefCell<B_N_WorkspaceWorkerResponse_2>>);
impl N_WorkspaceWorkerResponse_2 {
    pub fn new(f_kind: crate::public_types::S_a4e45d39032fc9551f62524186896e0dfeedd8c050807c79f9b1c0e265e403e6, f_name: crate::wire::WireText, f_message: crate::wire::WireText, f_stack: super::MaybeMissing<crate::wire::WireText>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_WorkspaceWorkerResponse_2{identity: std::rc::Rc::new(()), f_kind, f_name, f_message, f_stack})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_kind(&self)->crate::public_types::S_a4e45d39032fc9551f62524186896e0dfeedd8c050807c79f9b1c0e265e403e6{self.0.borrow().f_kind.clone()}
    pub fn f_name(&self)->crate::wire::WireText{self.0.borrow().f_name.clone()}
    pub fn f_message(&self)->crate::wire::WireText{self.0.borrow().f_message.clone()}
    pub fn f_stack(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_stack.clone()}
}
pub struct Z_N_WorkspaceWorkerResponse_2 {
    f_kind: crate::public_types::S_a4e45d39032fc9551f62524186896e0dfeedd8c050807c79f9b1c0e265e403e6,
    f_name: crate::wire::WireText,
    f_message: crate::wire::WireText,
    f_stack: super::MaybeMissing<crate::wire::WireText>,
}
impl Z_N_WorkspaceWorkerResponse_2 {
    pub fn new(f_kind: crate::public_types::S_a4e45d39032fc9551f62524186896e0dfeedd8c050807c79f9b1c0e265e403e6, f_name: crate::wire::WireText, f_message: crate::wire::WireText, f_stack: super::MaybeMissing<crate::wire::WireText>)->Self{Self{f_kind, f_name, f_message, f_stack}}
    pub fn f_kind(&self)->&crate::public_types::S_a4e45d39032fc9551f62524186896e0dfeedd8c050807c79f9b1c0e265e403e6{&self.f_kind}
    pub fn f_name(&self)->&crate::wire::WireText{&self.f_name}
    pub fn f_message(&self)->&crate::wire::WireText{&self.f_message}
    pub fn f_stack(&self)->&super::MaybeMissing<crate::wire::WireText>{&self.f_stack}
}

#[derive(Clone)] pub enum U_WorkspaceWorkerResponse_0 { V0(crate::public_types::port_worker_eb097b571d27::N_WorkspaceWorkerResponse_1), V1(crate::public_types::port_worker_eb097b571d27::N_WorkspaceWorkerResponse_2) }

pub enum R_U_WorkspaceWorkerResponse_0 { V0(super::Snapshot<crate::public_types::port_worker_eb097b571d27::Z_N_WorkspaceWorkerResponse_1>), V1(super::Snapshot<crate::public_types::port_worker_eb097b571d27::Z_N_WorkspaceWorkerResponse_2>) }

pub type T_WorkspaceWorkerResponse = crate::public_types::port_worker_eb097b571d27::U_WorkspaceWorkerResponse_0;


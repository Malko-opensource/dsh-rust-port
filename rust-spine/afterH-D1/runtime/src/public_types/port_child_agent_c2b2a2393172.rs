#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_DelegatedPolicyOverrides {
    identity: std::rc::Rc<()>,
    f_permissionPreset: super::MaybeUndefined<crate::public_types::S_a355ecc69440cd9cb0f7efa19ef298bce3206e9ab8c98660b8b831eec1f9bb9d>,
    f_sandboxMode: super::MaybeUndefined<crate::contracts::port_index_445cce11aec6::T_SandboxMode>,
    f_approvalPolicy: super::MaybeUndefined<crate::public_types::S_ead8a09a5892d366fef76ba09f606de741fa5834a95df053abcfc982c67e4843>,
}
#[derive(Clone)] pub struct T_DelegatedPolicyOverrides(std::rc::Rc<std::cell::RefCell<D_DelegatedPolicyOverrides>>);
impl T_DelegatedPolicyOverrides {
    pub fn new(f_permissionPreset: super::MaybeUndefined<crate::public_types::S_a355ecc69440cd9cb0f7efa19ef298bce3206e9ab8c98660b8b831eec1f9bb9d>, f_sandboxMode: super::MaybeUndefined<crate::contracts::port_index_445cce11aec6::T_SandboxMode>, f_approvalPolicy: super::MaybeUndefined<crate::public_types::S_ead8a09a5892d366fef76ba09f606de741fa5834a95df053abcfc982c67e4843>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_DelegatedPolicyOverrides{identity: std::rc::Rc::new(()), f_permissionPreset, f_sandboxMode, f_approvalPolicy})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_permissionPreset(&self)->super::MaybeUndefined<crate::public_types::S_a355ecc69440cd9cb0f7efa19ef298bce3206e9ab8c98660b8b831eec1f9bb9d>{self.0.borrow().f_permissionPreset.clone()}
    pub fn f_sandboxMode(&self)->super::MaybeUndefined<crate::contracts::port_index_445cce11aec6::T_SandboxMode>{self.0.borrow().f_sandboxMode.clone()}
    pub fn f_approvalPolicy(&self)->super::MaybeUndefined<crate::public_types::S_ead8a09a5892d366fef76ba09f606de741fa5834a95df053abcfc982c67e4843>{self.0.borrow().f_approvalPolicy.clone()}
}
pub struct F_DelegatedPolicyOverrides {
    f_permissionPreset: super::MaybeUndefined<crate::public_types::S_a355ecc69440cd9cb0f7efa19ef298bce3206e9ab8c98660b8b831eec1f9bb9d>,
    f_sandboxMode: super::MaybeUndefined<crate::contracts::port_index_445cce11aec6::T_SandboxMode>,
    f_approvalPolicy: super::MaybeUndefined<crate::public_types::S_ead8a09a5892d366fef76ba09f606de741fa5834a95df053abcfc982c67e4843>,
}
impl F_DelegatedPolicyOverrides {
    pub fn new(f_permissionPreset: super::MaybeUndefined<crate::public_types::S_a355ecc69440cd9cb0f7efa19ef298bce3206e9ab8c98660b8b831eec1f9bb9d>, f_sandboxMode: super::MaybeUndefined<crate::contracts::port_index_445cce11aec6::T_SandboxMode>, f_approvalPolicy: super::MaybeUndefined<crate::public_types::S_ead8a09a5892d366fef76ba09f606de741fa5834a95df053abcfc982c67e4843>)->Self{Self{f_permissionPreset, f_sandboxMode, f_approvalPolicy}}
    pub fn f_permissionPreset(&self)->&super::MaybeUndefined<crate::public_types::S_a355ecc69440cd9cb0f7efa19ef298bce3206e9ab8c98660b8b831eec1f9bb9d>{&self.f_permissionPreset}
    pub fn f_sandboxMode(&self)->&super::MaybeUndefined<crate::contracts::port_index_445cce11aec6::T_SandboxMode>{&self.f_sandboxMode}
    pub fn f_approvalPolicy(&self)->&super::MaybeUndefined<crate::public_types::S_ead8a09a5892d366fef76ba09f606de741fa5834a95df053abcfc982c67e4843>{&self.f_approvalPolicy}
}


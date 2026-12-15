#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_PatchExecutionRequest {
    identity: std::rc::Rc<()>,
    f_patch: crate::wire::WireText,
    f_sandboxPolicy: super::MaybeUndefined<crate::public_types::port_index_445cce11aec6::T_SandboxExecutionPolicy>,
}
#[derive(Clone)] pub struct T_PatchExecutionRequest(std::rc::Rc<std::cell::RefCell<D_PatchExecutionRequest>>);
impl T_PatchExecutionRequest {
    pub fn new(f_patch: crate::wire::WireText, f_sandboxPolicy: super::MaybeUndefined<crate::public_types::port_index_445cce11aec6::T_SandboxExecutionPolicy>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_PatchExecutionRequest{identity: std::rc::Rc::new(()), f_patch, f_sandboxPolicy})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_patch(&self)->crate::wire::WireText{self.0.borrow().f_patch.clone()}
    pub fn set_f_patch(&self,value:crate::wire::WireText){self.0.borrow_mut().f_patch=value;}
    pub fn f_sandboxPolicy(&self)->super::MaybeUndefined<crate::public_types::port_index_445cce11aec6::T_SandboxExecutionPolicy>{self.0.borrow().f_sandboxPolicy.clone()}
    pub fn set_f_sandboxPolicy(&self,value:super::MaybeUndefined<crate::public_types::port_index_445cce11aec6::T_SandboxExecutionPolicy>){self.0.borrow_mut().f_sandboxPolicy=value;}
}
pub struct F_PatchExecutionRequest {
    f_patch: crate::wire::WireText,
    f_sandboxPolicy: super::MaybeUndefined<super::Snapshot<crate::public_types::port_index_445cce11aec6::F_SandboxExecutionPolicy>>,
}
impl F_PatchExecutionRequest {
    pub fn new(f_patch: crate::wire::WireText, f_sandboxPolicy: super::MaybeUndefined<super::Snapshot<crate::public_types::port_index_445cce11aec6::F_SandboxExecutionPolicy>>)->Self{Self{f_patch, f_sandboxPolicy}}
    pub fn f_patch(&self)->&crate::wire::WireText{&self.f_patch}
    pub fn f_sandboxPolicy(&self)->&super::MaybeUndefined<super::Snapshot<crate::public_types::port_index_445cce11aec6::F_SandboxExecutionPolicy>>{&self.f_sandboxPolicy}
}


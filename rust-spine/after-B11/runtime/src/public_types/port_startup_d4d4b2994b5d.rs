#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_HeadlessStartupValues {
    identity: std::rc::Rc<()>,
    f_task: super::MaybeUndefined<crate::wire::WireText>,
    f_sessionId: super::MaybeUndefined<crate::wire::WireText>,
    f_json: bool,
    f_permissionMode: super::MaybeMissing<crate::wire::WireText>,
    f_approvalPolicy: super::MaybeMissing<crate::contracts::port_index_0f5386d38af1::T_ApprovalPolicy>,
    f_additionalWritableRoots: super::MaybeMissing<super::NativeArray<crate::wire::WireText>>,
}
#[derive(Clone)] pub struct T_HeadlessStartupValues(std::rc::Rc<std::cell::RefCell<D_HeadlessStartupValues>>);
impl T_HeadlessStartupValues {
    pub fn new(f_task: super::MaybeUndefined<crate::wire::WireText>, f_sessionId: super::MaybeUndefined<crate::wire::WireText>, f_json: bool, f_permissionMode: super::MaybeMissing<crate::wire::WireText>, f_approvalPolicy: super::MaybeMissing<crate::contracts::port_index_0f5386d38af1::T_ApprovalPolicy>, f_additionalWritableRoots: super::MaybeMissing<super::NativeArray<crate::wire::WireText>>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_HeadlessStartupValues{identity: std::rc::Rc::new(()), f_task, f_sessionId, f_json, f_permissionMode, f_approvalPolicy, f_additionalWritableRoots})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_task(&self)->super::MaybeUndefined<crate::wire::WireText>{self.0.borrow().f_task.clone()}
    pub fn set_f_task(&self,value:super::MaybeUndefined<crate::wire::WireText>){self.0.borrow_mut().f_task=value;}
    pub fn f_sessionId(&self)->super::MaybeUndefined<crate::wire::WireText>{self.0.borrow().f_sessionId.clone()}
    pub fn set_f_sessionId(&self,value:super::MaybeUndefined<crate::wire::WireText>){self.0.borrow_mut().f_sessionId=value;}
    pub fn f_json(&self)->bool{self.0.borrow().f_json.clone()}
    pub fn set_f_json(&self,value:bool){self.0.borrow_mut().f_json=value;}
    pub fn f_permissionMode(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_permissionMode.clone()}
    pub fn set_f_permissionMode(&self,value:super::MaybeMissing<crate::wire::WireText>){self.0.borrow_mut().f_permissionMode=value;}
    pub fn f_approvalPolicy(&self)->super::MaybeMissing<crate::contracts::port_index_0f5386d38af1::T_ApprovalPolicy>{self.0.borrow().f_approvalPolicy.clone()}
    pub fn set_f_approvalPolicy(&self,value:super::MaybeMissing<crate::contracts::port_index_0f5386d38af1::T_ApprovalPolicy>){self.0.borrow_mut().f_approvalPolicy=value;}
    pub fn f_additionalWritableRoots(&self)->super::MaybeMissing<super::NativeArray<crate::wire::WireText>>{self.0.borrow().f_additionalWritableRoots.clone()}
    pub fn set_f_additionalWritableRoots(&self,value:super::MaybeMissing<super::NativeArray<crate::wire::WireText>>){self.0.borrow_mut().f_additionalWritableRoots=value;}
}
pub struct F_HeadlessStartupValues {
    f_task: super::MaybeUndefined<crate::wire::WireText>,
    f_sessionId: super::MaybeUndefined<crate::wire::WireText>,
    f_json: bool,
    f_permissionMode: super::MaybeMissing<crate::wire::WireText>,
    f_approvalPolicy: super::MaybeMissing<crate::contracts::port_index_0f5386d38af1::T_ApprovalPolicy>,
    f_additionalWritableRoots: super::MaybeMissing<super::FrozenArray<crate::wire::WireText>>,
}
impl F_HeadlessStartupValues {
    pub fn new(f_task: super::MaybeUndefined<crate::wire::WireText>, f_sessionId: super::MaybeUndefined<crate::wire::WireText>, f_json: bool, f_permissionMode: super::MaybeMissing<crate::wire::WireText>, f_approvalPolicy: super::MaybeMissing<crate::contracts::port_index_0f5386d38af1::T_ApprovalPolicy>, f_additionalWritableRoots: super::MaybeMissing<super::FrozenArray<crate::wire::WireText>>)->Self{Self{f_task, f_sessionId, f_json, f_permissionMode, f_approvalPolicy, f_additionalWritableRoots}}
    pub fn f_task(&self)->&super::MaybeUndefined<crate::wire::WireText>{&self.f_task}
    pub fn f_sessionId(&self)->&super::MaybeUndefined<crate::wire::WireText>{&self.f_sessionId}
    pub fn f_json(&self)->&bool{&self.f_json}
    pub fn f_permissionMode(&self)->&super::MaybeMissing<crate::wire::WireText>{&self.f_permissionMode}
    pub fn f_approvalPolicy(&self)->&super::MaybeMissing<crate::contracts::port_index_0f5386d38af1::T_ApprovalPolicy>{&self.f_approvalPolicy}
    pub fn f_additionalWritableRoots(&self)->&super::MaybeMissing<super::FrozenArray<crate::wire::WireText>>{&self.f_additionalWritableRoots}
}


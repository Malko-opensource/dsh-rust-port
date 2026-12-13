#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_HookOutput {
    identity: std::rc::Rc<()>,
    f_exitCode: super::MaybeUndefined<f64>,
    f_stderr: crate::wire::WireText,
    f_stdout: crate::wire::WireText,
    f_continue: super::MaybeMissing<bool>,
    f_stopReason: super::MaybeMissing<crate::wire::WireText>,
    f_decision: super::MaybeMissing<crate::public_types::S_364ca4ac8f95f074b620c1389bd500c0fc3186cb8a9255beca2b62348b697170>,
    f_reason: super::MaybeMissing<crate::wire::WireText>,
    f_hookEventName: super::MaybeMissing<crate::wire::WireText>,
    f_additionalContext: super::MaybeMissing<crate::wire::WireText>,
    f_systemMessage: super::MaybeMissing<crate::wire::WireText>,
    f_updatedInput: super::MaybeMissing<super::Dictionary<super::Unknown>>,
}
#[derive(Clone)] pub struct T_HookOutput(std::rc::Rc<std::cell::RefCell<D_HookOutput>>);
impl T_HookOutput {
    pub fn new(f_exitCode: super::MaybeUndefined<f64>, f_stderr: crate::wire::WireText, f_stdout: crate::wire::WireText, f_continue: super::MaybeMissing<bool>, f_stopReason: super::MaybeMissing<crate::wire::WireText>, f_decision: super::MaybeMissing<crate::public_types::S_364ca4ac8f95f074b620c1389bd500c0fc3186cb8a9255beca2b62348b697170>, f_reason: super::MaybeMissing<crate::wire::WireText>, f_hookEventName: super::MaybeMissing<crate::wire::WireText>, f_additionalContext: super::MaybeMissing<crate::wire::WireText>, f_systemMessage: super::MaybeMissing<crate::wire::WireText>, f_updatedInput: super::MaybeMissing<super::Dictionary<super::Unknown>>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_HookOutput{identity: std::rc::Rc::new(()), f_exitCode, f_stderr, f_stdout, f_continue, f_stopReason, f_decision, f_reason, f_hookEventName, f_additionalContext, f_systemMessage, f_updatedInput})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_exitCode(&self)->super::MaybeUndefined<f64>{self.0.borrow().f_exitCode.clone()}
    pub fn set_f_exitCode(&self,value:super::MaybeUndefined<f64>){self.0.borrow_mut().f_exitCode=value;}
    pub fn f_stderr(&self)->crate::wire::WireText{self.0.borrow().f_stderr.clone()}
    pub fn set_f_stderr(&self,value:crate::wire::WireText){self.0.borrow_mut().f_stderr=value;}
    pub fn f_stdout(&self)->crate::wire::WireText{self.0.borrow().f_stdout.clone()}
    pub fn set_f_stdout(&self,value:crate::wire::WireText){self.0.borrow_mut().f_stdout=value;}
    pub fn f_continue(&self)->super::MaybeMissing<bool>{self.0.borrow().f_continue.clone()}
    pub fn set_f_continue(&self,value:super::MaybeMissing<bool>){self.0.borrow_mut().f_continue=value;}
    pub fn f_stopReason(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_stopReason.clone()}
    pub fn set_f_stopReason(&self,value:super::MaybeMissing<crate::wire::WireText>){self.0.borrow_mut().f_stopReason=value;}
    pub fn f_decision(&self)->super::MaybeMissing<crate::public_types::S_364ca4ac8f95f074b620c1389bd500c0fc3186cb8a9255beca2b62348b697170>{self.0.borrow().f_decision.clone()}
    pub fn set_f_decision(&self,value:super::MaybeMissing<crate::public_types::S_364ca4ac8f95f074b620c1389bd500c0fc3186cb8a9255beca2b62348b697170>){self.0.borrow_mut().f_decision=value;}
    pub fn f_reason(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_reason.clone()}
    pub fn set_f_reason(&self,value:super::MaybeMissing<crate::wire::WireText>){self.0.borrow_mut().f_reason=value;}
    pub fn f_hookEventName(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_hookEventName.clone()}
    pub fn set_f_hookEventName(&self,value:super::MaybeMissing<crate::wire::WireText>){self.0.borrow_mut().f_hookEventName=value;}
    pub fn f_additionalContext(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_additionalContext.clone()}
    pub fn set_f_additionalContext(&self,value:super::MaybeMissing<crate::wire::WireText>){self.0.borrow_mut().f_additionalContext=value;}
    pub fn f_systemMessage(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_systemMessage.clone()}
    pub fn set_f_systemMessage(&self,value:super::MaybeMissing<crate::wire::WireText>){self.0.borrow_mut().f_systemMessage=value;}
    pub fn f_updatedInput(&self)->super::MaybeMissing<super::Dictionary<super::Unknown>>{self.0.borrow().f_updatedInput.clone()}
    pub fn set_f_updatedInput(&self,value:super::MaybeMissing<super::Dictionary<super::Unknown>>){self.0.borrow_mut().f_updatedInput=value;}
}


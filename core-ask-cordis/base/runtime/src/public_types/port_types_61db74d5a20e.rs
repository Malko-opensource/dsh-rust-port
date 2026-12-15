#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_WorkflowMeta {
    identity: std::rc::Rc<()>,
    f_name: crate::wire::WireText,
    f_description: crate::wire::WireText,
    f_whenToUse: super::MaybeMissing<crate::wire::WireText>,
    f_phases: super::MaybeMissing<super::NativeArray<crate::public_types::port_types_61db74d5a20e::T_WorkflowPhase>>,
}
#[derive(Clone)] pub struct T_WorkflowMeta(std::rc::Rc<std::cell::RefCell<D_WorkflowMeta>>);
impl T_WorkflowMeta {
    pub fn new(f_name: crate::wire::WireText, f_description: crate::wire::WireText, f_whenToUse: super::MaybeMissing<crate::wire::WireText>, f_phases: super::MaybeMissing<super::NativeArray<crate::public_types::port_types_61db74d5a20e::T_WorkflowPhase>>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_WorkflowMeta{identity: std::rc::Rc::new(()), f_name, f_description, f_whenToUse, f_phases})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_name(&self)->crate::wire::WireText{self.0.borrow().f_name.clone()}
    pub fn set_f_name(&self,value:crate::wire::WireText){self.0.borrow_mut().f_name=value;}
    pub fn f_description(&self)->crate::wire::WireText{self.0.borrow().f_description.clone()}
    pub fn set_f_description(&self,value:crate::wire::WireText){self.0.borrow_mut().f_description=value;}
    pub fn f_whenToUse(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_whenToUse.clone()}
    pub fn set_f_whenToUse(&self,value:super::MaybeMissing<crate::wire::WireText>){self.0.borrow_mut().f_whenToUse=value;}
    pub fn f_phases(&self)->super::MaybeMissing<super::NativeArray<crate::public_types::port_types_61db74d5a20e::T_WorkflowPhase>>{self.0.borrow().f_phases.clone()}
    pub fn set_f_phases(&self,value:super::MaybeMissing<super::NativeArray<crate::public_types::port_types_61db74d5a20e::T_WorkflowPhase>>){self.0.borrow_mut().f_phases=value;}
}
pub struct F_WorkflowMeta {
    f_name: crate::wire::WireText,
    f_description: crate::wire::WireText,
    f_whenToUse: super::MaybeMissing<crate::wire::WireText>,
    f_phases: super::MaybeMissing<super::FrozenArray<super::Snapshot<crate::public_types::port_types_61db74d5a20e::F_WorkflowPhase>>>,
}
impl F_WorkflowMeta {
    pub fn new(f_name: crate::wire::WireText, f_description: crate::wire::WireText, f_whenToUse: super::MaybeMissing<crate::wire::WireText>, f_phases: super::MaybeMissing<super::FrozenArray<super::Snapshot<crate::public_types::port_types_61db74d5a20e::F_WorkflowPhase>>>)->Self{Self{f_name, f_description, f_whenToUse, f_phases}}
    pub fn f_name(&self)->&crate::wire::WireText{&self.f_name}
    pub fn f_description(&self)->&crate::wire::WireText{&self.f_description}
    pub fn f_whenToUse(&self)->&super::MaybeMissing<crate::wire::WireText>{&self.f_whenToUse}
    pub fn f_phases(&self)->&super::MaybeMissing<super::FrozenArray<super::Snapshot<crate::public_types::port_types_61db74d5a20e::F_WorkflowPhase>>>{&self.f_phases}
}

struct D_WorkflowPhase {
    identity: std::rc::Rc<()>,
    f_title: crate::wire::WireText,
    f_detail: super::MaybeMissing<crate::wire::WireText>,
    f_provider: super::MaybeMissing<crate::wire::WireText>,
    f_model: super::MaybeMissing<crate::wire::WireText>,
}
#[derive(Clone)] pub struct T_WorkflowPhase(std::rc::Rc<std::cell::RefCell<D_WorkflowPhase>>);
impl T_WorkflowPhase {
    pub fn new(f_title: crate::wire::WireText, f_detail: super::MaybeMissing<crate::wire::WireText>, f_provider: super::MaybeMissing<crate::wire::WireText>, f_model: super::MaybeMissing<crate::wire::WireText>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_WorkflowPhase{identity: std::rc::Rc::new(()), f_title, f_detail, f_provider, f_model})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_title(&self)->crate::wire::WireText{self.0.borrow().f_title.clone()}
    pub fn set_f_title(&self,value:crate::wire::WireText){self.0.borrow_mut().f_title=value;}
    pub fn f_detail(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_detail.clone()}
    pub fn set_f_detail(&self,value:super::MaybeMissing<crate::wire::WireText>){self.0.borrow_mut().f_detail=value;}
    pub fn f_provider(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_provider.clone()}
    pub fn set_f_provider(&self,value:super::MaybeMissing<crate::wire::WireText>){self.0.borrow_mut().f_provider=value;}
    pub fn f_model(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_model.clone()}
    pub fn set_f_model(&self,value:super::MaybeMissing<crate::wire::WireText>){self.0.borrow_mut().f_model=value;}
}
pub struct F_WorkflowPhase {
    f_title: crate::wire::WireText,
    f_detail: super::MaybeMissing<crate::wire::WireText>,
    f_provider: super::MaybeMissing<crate::wire::WireText>,
    f_model: super::MaybeMissing<crate::wire::WireText>,
}
impl F_WorkflowPhase {
    pub fn new(f_title: crate::wire::WireText, f_detail: super::MaybeMissing<crate::wire::WireText>, f_provider: super::MaybeMissing<crate::wire::WireText>, f_model: super::MaybeMissing<crate::wire::WireText>)->Self{Self{f_title, f_detail, f_provider, f_model}}
    pub fn f_title(&self)->&crate::wire::WireText{&self.f_title}
    pub fn f_detail(&self)->&super::MaybeMissing<crate::wire::WireText>{&self.f_detail}
    pub fn f_provider(&self)->&super::MaybeMissing<crate::wire::WireText>{&self.f_provider}
    pub fn f_model(&self)->&super::MaybeMissing<crate::wire::WireText>{&self.f_model}
}

struct D_WorkflowResult {
    identity: std::rc::Rc<()>,
    f_value: super::Unknown,
    f_stopReason: crate::contracts::port_types_61db74d5a20e::T_WorkflowStopReason,
    f_error: super::MaybeMissing<crate::wire::WireText>,
    f_errorCode: super::MaybeMissing<crate::contracts::port_index_be49d0208e61::T_WorkflowErrorCode>,
    f_agentsStarted: f64,
}
#[derive(Clone)] pub struct T_WorkflowResult(std::rc::Rc<std::cell::RefCell<D_WorkflowResult>>);
impl T_WorkflowResult {
    pub fn new(f_value: super::Unknown, f_stopReason: crate::contracts::port_types_61db74d5a20e::T_WorkflowStopReason, f_error: super::MaybeMissing<crate::wire::WireText>, f_errorCode: super::MaybeMissing<crate::contracts::port_index_be49d0208e61::T_WorkflowErrorCode>, f_agentsStarted: f64)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_WorkflowResult{identity: std::rc::Rc::new(()), f_value, f_stopReason, f_error, f_errorCode, f_agentsStarted})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_value(&self)->super::Unknown{self.0.borrow().f_value.clone()}
    pub fn set_f_value(&self,value:super::Unknown){self.0.borrow_mut().f_value=value;}
    pub fn f_stopReason(&self)->crate::contracts::port_types_61db74d5a20e::T_WorkflowStopReason{self.0.borrow().f_stopReason.clone()}
    pub fn set_f_stopReason(&self,value:crate::contracts::port_types_61db74d5a20e::T_WorkflowStopReason){self.0.borrow_mut().f_stopReason=value;}
    pub fn f_error(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_error.clone()}
    pub fn set_f_error(&self,value:super::MaybeMissing<crate::wire::WireText>){self.0.borrow_mut().f_error=value;}
    pub fn f_errorCode(&self)->super::MaybeMissing<crate::contracts::port_index_be49d0208e61::T_WorkflowErrorCode>{self.0.borrow().f_errorCode.clone()}
    pub fn set_f_errorCode(&self,value:super::MaybeMissing<crate::contracts::port_index_be49d0208e61::T_WorkflowErrorCode>){self.0.borrow_mut().f_errorCode=value;}
    pub fn f_agentsStarted(&self)->f64{self.0.borrow().f_agentsStarted.clone()}
    pub fn set_f_agentsStarted(&self,value:f64){self.0.borrow_mut().f_agentsStarted=value;}
}


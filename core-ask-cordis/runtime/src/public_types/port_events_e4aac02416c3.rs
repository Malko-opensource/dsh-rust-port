#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_HookResultRecord {
    identity: std::rc::Rc<()>,
    f_turn: f64,
    f_point: crate::wire::WireText,
    f_handlerId: crate::wire::WireText,
    f_output: crate::public_types::port_types_63ac6492d75d::T_HookOutput,
    f_stderrSummaryMaxChars: f64,
    f_durationMs: f64,
}
#[derive(Clone)] pub struct T_HookResultRecord(std::rc::Rc<std::cell::RefCell<D_HookResultRecord>>);
impl T_HookResultRecord {
    pub fn new(f_turn: f64, f_point: crate::wire::WireText, f_handlerId: crate::wire::WireText, f_output: crate::public_types::port_types_63ac6492d75d::T_HookOutput, f_stderrSummaryMaxChars: f64, f_durationMs: f64)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_HookResultRecord{identity: std::rc::Rc::new(()), f_turn, f_point, f_handlerId, f_output, f_stderrSummaryMaxChars, f_durationMs})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_turn(&self)->f64{self.0.borrow().f_turn.clone()}
    pub fn set_f_turn(&self,value:f64){self.0.borrow_mut().f_turn=value;}
    pub fn f_point(&self)->crate::wire::WireText{self.0.borrow().f_point.clone()}
    pub fn set_f_point(&self,value:crate::wire::WireText){self.0.borrow_mut().f_point=value;}
    pub fn f_handlerId(&self)->crate::wire::WireText{self.0.borrow().f_handlerId.clone()}
    pub fn set_f_handlerId(&self,value:crate::wire::WireText){self.0.borrow_mut().f_handlerId=value;}
    pub fn f_output(&self)->crate::public_types::port_types_63ac6492d75d::T_HookOutput{self.0.borrow().f_output.clone()}
    pub fn set_f_output(&self,value:crate::public_types::port_types_63ac6492d75d::T_HookOutput){self.0.borrow_mut().f_output=value;}
    pub fn f_stderrSummaryMaxChars(&self)->f64{self.0.borrow().f_stderrSummaryMaxChars.clone()}
    pub fn set_f_stderrSummaryMaxChars(&self,value:f64){self.0.borrow_mut().f_stderrSummaryMaxChars=value;}
    pub fn f_durationMs(&self)->f64{self.0.borrow().f_durationMs.clone()}
    pub fn set_f_durationMs(&self,value:f64){self.0.borrow_mut().f_durationMs=value;}
}


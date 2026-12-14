#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_RunHookResult {
    identity: std::rc::Rc<()>,
    f_output: crate::public_types::port_types_63ac6492d75d::T_HookOutput,
    f_durationMs: f64,
}
#[derive(Clone)] pub struct T_RunHookResult(std::rc::Rc<std::cell::RefCell<D_RunHookResult>>);
impl T_RunHookResult {
    pub fn new(f_output: crate::public_types::port_types_63ac6492d75d::T_HookOutput, f_durationMs: f64)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_RunHookResult{identity: std::rc::Rc::new(()), f_output, f_durationMs})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_output(&self)->crate::public_types::port_types_63ac6492d75d::T_HookOutput{self.0.borrow().f_output.clone()}
    pub fn set_f_output(&self,value:crate::public_types::port_types_63ac6492d75d::T_HookOutput){self.0.borrow_mut().f_output=value;}
    pub fn f_durationMs(&self)->f64{self.0.borrow().f_durationMs.clone()}
    pub fn set_f_durationMs(&self,value:f64){self.0.borrow_mut().f_durationMs=value;}
}


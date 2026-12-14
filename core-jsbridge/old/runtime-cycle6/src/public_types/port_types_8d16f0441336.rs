#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_SessionStatsProjection {
    identity: std::rc::Rc<()>,
    f_turns: f64,
    f_steps: f64,
    f_llmMs: f64,
    f_toolMs: f64,
    f_ttftMs: f64,
    f_ttftSteps: f64,
    f_decodeMs: f64,
    f_decodeTokens: f64,
}
#[derive(Clone)] pub struct T_SessionStatsProjection(std::rc::Rc<std::cell::RefCell<D_SessionStatsProjection>>);
impl T_SessionStatsProjection {
    pub fn new(f_turns: f64, f_steps: f64, f_llmMs: f64, f_toolMs: f64, f_ttftMs: f64, f_ttftSteps: f64, f_decodeMs: f64, f_decodeTokens: f64)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_SessionStatsProjection{identity: std::rc::Rc::new(()), f_turns, f_steps, f_llmMs, f_toolMs, f_ttftMs, f_ttftSteps, f_decodeMs, f_decodeTokens})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_turns(&self)->f64{self.0.borrow().f_turns.clone()}
    pub fn set_f_turns(&self,value:f64){self.0.borrow_mut().f_turns=value;}
    pub fn f_steps(&self)->f64{self.0.borrow().f_steps.clone()}
    pub fn set_f_steps(&self,value:f64){self.0.borrow_mut().f_steps=value;}
    pub fn f_llmMs(&self)->f64{self.0.borrow().f_llmMs.clone()}
    pub fn set_f_llmMs(&self,value:f64){self.0.borrow_mut().f_llmMs=value;}
    pub fn f_toolMs(&self)->f64{self.0.borrow().f_toolMs.clone()}
    pub fn set_f_toolMs(&self,value:f64){self.0.borrow_mut().f_toolMs=value;}
    pub fn f_ttftMs(&self)->f64{self.0.borrow().f_ttftMs.clone()}
    pub fn set_f_ttftMs(&self,value:f64){self.0.borrow_mut().f_ttftMs=value;}
    pub fn f_ttftSteps(&self)->f64{self.0.borrow().f_ttftSteps.clone()}
    pub fn set_f_ttftSteps(&self,value:f64){self.0.borrow_mut().f_ttftSteps=value;}
    pub fn f_decodeMs(&self)->f64{self.0.borrow().f_decodeMs.clone()}
    pub fn set_f_decodeMs(&self,value:f64){self.0.borrow_mut().f_decodeMs=value;}
    pub fn f_decodeTokens(&self)->f64{self.0.borrow().f_decodeTokens.clone()}
    pub fn set_f_decodeTokens(&self,value:f64){self.0.borrow_mut().f_decodeTokens=value;}
}
pub struct F_SessionStatsProjection {
    f_turns: f64,
    f_steps: f64,
    f_llmMs: f64,
    f_toolMs: f64,
    f_ttftMs: f64,
    f_ttftSteps: f64,
    f_decodeMs: f64,
    f_decodeTokens: f64,
}
impl F_SessionStatsProjection {
    pub fn new(f_turns: f64, f_steps: f64, f_llmMs: f64, f_toolMs: f64, f_ttftMs: f64, f_ttftSteps: f64, f_decodeMs: f64, f_decodeTokens: f64)->Self{Self{f_turns, f_steps, f_llmMs, f_toolMs, f_ttftMs, f_ttftSteps, f_decodeMs, f_decodeTokens}}
    pub fn f_turns(&self)->&f64{&self.f_turns}
    pub fn f_steps(&self)->&f64{&self.f_steps}
    pub fn f_llmMs(&self)->&f64{&self.f_llmMs}
    pub fn f_toolMs(&self)->&f64{&self.f_toolMs}
    pub fn f_ttftMs(&self)->&f64{&self.f_ttftMs}
    pub fn f_ttftSteps(&self)->&f64{&self.f_ttftSteps}
    pub fn f_decodeMs(&self)->&f64{&self.f_decodeMs}
    pub fn f_decodeTokens(&self)->&f64{&self.f_decodeTokens}
}


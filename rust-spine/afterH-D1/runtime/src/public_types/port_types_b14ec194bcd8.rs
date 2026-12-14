#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_TurnOutlineEntry {
    identity: std::rc::Rc<()>,
    f_turn: f64,
    f_seq: crate::brands::port_types_22a48cfd3f08::T_SessionSeq,
    f_prompt: crate::wire::WireText,
    f_response: crate::wire::WireText,
}
#[derive(Clone)] pub struct T_TurnOutlineEntry(std::rc::Rc<std::cell::RefCell<D_TurnOutlineEntry>>);
impl T_TurnOutlineEntry {
    pub fn new(f_turn: f64, f_seq: crate::brands::port_types_22a48cfd3f08::T_SessionSeq, f_prompt: crate::wire::WireText, f_response: crate::wire::WireText)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_TurnOutlineEntry{identity: std::rc::Rc::new(()), f_turn, f_seq, f_prompt, f_response})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_turn(&self)->f64{self.0.borrow().f_turn.clone()}
    pub fn f_seq(&self)->crate::brands::port_types_22a48cfd3f08::T_SessionSeq{self.0.borrow().f_seq.clone()}
    pub fn f_prompt(&self)->crate::wire::WireText{self.0.borrow().f_prompt.clone()}
    pub fn f_response(&self)->crate::wire::WireText{self.0.borrow().f_response.clone()}
}
pub struct F_TurnOutlineEntry {
    f_turn: f64,
    f_seq: crate::brands::port_types_22a48cfd3f08::T_SessionSeq,
    f_prompt: crate::wire::WireText,
    f_response: crate::wire::WireText,
}
impl F_TurnOutlineEntry {
    pub fn new(f_turn: f64, f_seq: crate::brands::port_types_22a48cfd3f08::T_SessionSeq, f_prompt: crate::wire::WireText, f_response: crate::wire::WireText)->Self{Self{f_turn, f_seq, f_prompt, f_response}}
    pub fn f_turn(&self)->&f64{&self.f_turn}
    pub fn f_seq(&self)->&crate::brands::port_types_22a48cfd3f08::T_SessionSeq{&self.f_seq}
    pub fn f_prompt(&self)->&crate::wire::WireText{&self.f_prompt}
    pub fn f_response(&self)->&crate::wire::WireText{&self.f_response}
}

struct D_TurnOutlineState {
    identity: std::rc::Rc<()>,
    f_turns: super::ReadonlyArray<crate::public_types::port_types_b14ec194bcd8::T_TurnOutlineEntry>,
    f_draft: crate::wire::WireText,
}
#[derive(Clone)] pub struct T_TurnOutlineState(std::rc::Rc<std::cell::RefCell<D_TurnOutlineState>>);
impl T_TurnOutlineState {
    pub fn new(f_turns: super::ReadonlyArray<crate::public_types::port_types_b14ec194bcd8::T_TurnOutlineEntry>, f_draft: crate::wire::WireText)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_TurnOutlineState{identity: std::rc::Rc::new(()), f_turns, f_draft})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_turns(&self)->super::ReadonlyArray<crate::public_types::port_types_b14ec194bcd8::T_TurnOutlineEntry>{self.0.borrow().f_turns.clone()}
    pub fn f_draft(&self)->crate::wire::WireText{self.0.borrow().f_draft.clone()}
}
pub struct F_TurnOutlineState {
    f_turns: super::FrozenArray<super::Snapshot<crate::public_types::port_types_b14ec194bcd8::F_TurnOutlineEntry>>,
    f_draft: crate::wire::WireText,
}
impl F_TurnOutlineState {
    pub fn new(f_turns: super::FrozenArray<super::Snapshot<crate::public_types::port_types_b14ec194bcd8::F_TurnOutlineEntry>>, f_draft: crate::wire::WireText)->Self{Self{f_turns, f_draft}}
    pub fn f_turns(&self)->&super::FrozenArray<super::Snapshot<crate::public_types::port_types_b14ec194bcd8::F_TurnOutlineEntry>>{&self.f_turns}
    pub fn f_draft(&self)->&crate::wire::WireText{&self.f_draft}
}


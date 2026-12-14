#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_LoggedCall {
    identity: std::rc::Rc<()>,
    f_endpoint: crate::wire::WireText,
    f_args: super::ReadonlyArray<super::Unknown>,
    f_state: crate::public_types::S_da87cec49bf9fa9cd3e1d89529394835c61463b339c918d476ce2aed9860e593,
    f_result: super::Unknown,
    f_seq: f64,
}
#[derive(Clone)] pub struct T_LoggedCall(std::rc::Rc<std::cell::RefCell<D_LoggedCall>>);
impl T_LoggedCall {
    pub fn new(f_endpoint: crate::wire::WireText, f_args: super::ReadonlyArray<super::Unknown>, f_state: crate::public_types::S_da87cec49bf9fa9cd3e1d89529394835c61463b339c918d476ce2aed9860e593, f_result: super::Unknown, f_seq: f64)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_LoggedCall{identity: std::rc::Rc::new(()), f_endpoint, f_args, f_state, f_result, f_seq})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_endpoint(&self)->crate::wire::WireText{self.0.borrow().f_endpoint.clone()}
    pub fn f_args(&self)->super::ReadonlyArray<super::Unknown>{self.0.borrow().f_args.clone()}
    pub fn f_state(&self)->crate::public_types::S_da87cec49bf9fa9cd3e1d89529394835c61463b339c918d476ce2aed9860e593{self.0.borrow().f_state.clone()}
    pub fn f_result(&self)->super::Unknown{self.0.borrow().f_result.clone()}
    pub fn f_seq(&self)->f64{self.0.borrow().f_seq.clone()}
}

struct D_LoggedStream {
    identity: std::rc::Rc<()>,
    f_endpoint: crate::wire::WireText,
    f_args: super::ReadonlyArray<super::Unknown>,
    f_state: crate::public_types::S_368316c0faa377772e1916a20541b2a6fbdef3a05ea65d1d7145f9f026f15567,
    f_pushed: f64,
    f_seq: f64,
}
#[derive(Clone)] pub struct T_LoggedStream(std::rc::Rc<std::cell::RefCell<D_LoggedStream>>);
impl T_LoggedStream {
    pub fn new(f_endpoint: crate::wire::WireText, f_args: super::ReadonlyArray<super::Unknown>, f_state: crate::public_types::S_368316c0faa377772e1916a20541b2a6fbdef3a05ea65d1d7145f9f026f15567, f_pushed: f64, f_seq: f64)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_LoggedStream{identity: std::rc::Rc::new(()), f_endpoint, f_args, f_state, f_pushed, f_seq})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_endpoint(&self)->crate::wire::WireText{self.0.borrow().f_endpoint.clone()}
    pub fn f_args(&self)->super::ReadonlyArray<super::Unknown>{self.0.borrow().f_args.clone()}
    pub fn f_state(&self)->crate::public_types::S_368316c0faa377772e1916a20541b2a6fbdef3a05ea65d1d7145f9f026f15567{self.0.borrow().f_state.clone()}
    pub fn f_pushed(&self)->f64{self.0.borrow().f_pushed.clone()}
    pub fn f_seq(&self)->f64{self.0.borrow().f_seq.clone()}
}


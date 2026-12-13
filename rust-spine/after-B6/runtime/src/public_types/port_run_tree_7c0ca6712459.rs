#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_RunTree {
    identity: std::rc::Rc<()>,
    f_pid: super::MaybeUndefined<f64>,
    f_grouped: bool,
}
#[derive(Clone)] pub struct T_RunTree(std::rc::Rc<std::cell::RefCell<D_RunTree>>);
impl T_RunTree {
    pub fn new(f_pid: super::MaybeUndefined<f64>, f_grouped: bool)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_RunTree{identity: std::rc::Rc::new(()), f_pid, f_grouped})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_pid(&self)->super::MaybeUndefined<f64>{self.0.borrow().f_pid.clone()}
    pub fn set_f_pid(&self,value:super::MaybeUndefined<f64>){self.0.borrow_mut().f_pid=value;}
    pub fn f_grouped(&self)->bool{self.0.borrow().f_grouped.clone()}
    pub fn set_f_grouped(&self,value:bool){self.0.borrow_mut().f_grouped=value;}
}
pub struct F_RunTree {
    f_pid: super::MaybeUndefined<f64>,
    f_grouped: bool,
}
impl F_RunTree {
    pub fn new(f_pid: super::MaybeUndefined<f64>, f_grouped: bool)->Self{Self{f_pid, f_grouped}}
    pub fn f_pid(&self)->&super::MaybeUndefined<f64>{&self.f_pid}
    pub fn f_grouped(&self)->&bool{&self.f_grouped}
}


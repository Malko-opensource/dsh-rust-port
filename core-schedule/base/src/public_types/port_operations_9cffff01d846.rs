#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_PackageViewResult {
    identity: std::rc::Rc<()>,
    f_exitCode: super::Nullable<f64>,
    f_stdout: crate::wire::WireText,
    f_stderr: crate::wire::WireText,
    f_timedOut: bool,
    f_cause: super::MaybeMissing<super::Unknown>,
}
#[derive(Clone)] pub struct T_PackageViewResult(std::rc::Rc<std::cell::RefCell<D_PackageViewResult>>);
impl T_PackageViewResult {
    pub fn new(f_exitCode: super::Nullable<f64>, f_stdout: crate::wire::WireText, f_stderr: crate::wire::WireText, f_timedOut: bool, f_cause: super::MaybeMissing<super::Unknown>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_PackageViewResult{identity: std::rc::Rc::new(()), f_exitCode, f_stdout, f_stderr, f_timedOut, f_cause})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_exitCode(&self)->super::Nullable<f64>{self.0.borrow().f_exitCode.clone()}
    pub fn set_f_exitCode(&self,value:super::Nullable<f64>){self.0.borrow_mut().f_exitCode=value;}
    pub fn f_stdout(&self)->crate::wire::WireText{self.0.borrow().f_stdout.clone()}
    pub fn set_f_stdout(&self,value:crate::wire::WireText){self.0.borrow_mut().f_stdout=value;}
    pub fn f_stderr(&self)->crate::wire::WireText{self.0.borrow().f_stderr.clone()}
    pub fn set_f_stderr(&self,value:crate::wire::WireText){self.0.borrow_mut().f_stderr=value;}
    pub fn f_timedOut(&self)->bool{self.0.borrow().f_timedOut.clone()}
    pub fn set_f_timedOut(&self,value:bool){self.0.borrow_mut().f_timedOut=value;}
    pub fn f_cause(&self)->super::MaybeMissing<super::Unknown>{self.0.borrow().f_cause.clone()}
    pub fn set_f_cause(&self,value:super::MaybeMissing<super::Unknown>){self.0.borrow_mut().f_cause=value;}
}


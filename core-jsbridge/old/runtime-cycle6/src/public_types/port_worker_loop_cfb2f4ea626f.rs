#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_WorkerErrorHandlers {
    identity: std::rc::Rc<()>,
    f_uncaughtException: super::NativeCallable<super::Unknown, (super::Unknown,), Vec<super::Unknown>, super::IgnoredReturn>,
    f_unhandledRejection: super::NativeCallable<super::Unknown, (super::Unknown,), Vec<super::Unknown>, super::IgnoredReturn>,
}
#[derive(Clone)] pub struct T_WorkerErrorHandlers(std::rc::Rc<std::cell::RefCell<D_WorkerErrorHandlers>>);
impl T_WorkerErrorHandlers {
    pub fn new(f_uncaughtException: super::NativeCallable<super::Unknown, (super::Unknown,), Vec<super::Unknown>, super::IgnoredReturn>, f_unhandledRejection: super::NativeCallable<super::Unknown, (super::Unknown,), Vec<super::Unknown>, super::IgnoredReturn>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_WorkerErrorHandlers{identity: std::rc::Rc::new(()), f_uncaughtException, f_unhandledRejection})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_uncaughtException(&self)->super::NativeCallable<super::Unknown, (super::Unknown,), Vec<super::Unknown>, super::IgnoredReturn>{self.0.borrow().f_uncaughtException.clone()}
    pub fn f_unhandledRejection(&self)->super::NativeCallable<super::Unknown, (super::Unknown,), Vec<super::Unknown>, super::IgnoredReturn>{self.0.borrow().f_unhandledRejection.clone()}
}


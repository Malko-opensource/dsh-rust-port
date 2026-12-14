#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_ShellIo {
    identity: std::rc::Rc<()>,
    f_stdin: crate::wire::WireText,
    f_out: super::NativeCallable<super::Unknown, (crate::wire::WireText,), Vec<super::Unknown>, super::IgnoredReturn>,
    f_err: super::NativeCallable<super::Unknown, (crate::wire::WireText,), Vec<super::Unknown>, super::IgnoredReturn>,
}
#[derive(Clone)] pub struct T_ShellIo(std::rc::Rc<std::cell::RefCell<D_ShellIo>>);
impl T_ShellIo {
    pub fn new(f_stdin: crate::wire::WireText, f_out: super::NativeCallable<super::Unknown, (crate::wire::WireText,), Vec<super::Unknown>, super::IgnoredReturn>, f_err: super::NativeCallable<super::Unknown, (crate::wire::WireText,), Vec<super::Unknown>, super::IgnoredReturn>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_ShellIo{identity: std::rc::Rc::new(()), f_stdin, f_out, f_err})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_stdin(&self)->crate::wire::WireText{self.0.borrow().f_stdin.clone()}
    pub fn f_out(&self)->super::NativeCallable<super::Unknown, (crate::wire::WireText,), Vec<super::Unknown>, super::IgnoredReturn>{self.0.borrow().f_out.clone()}
    pub fn f_err(&self)->super::NativeCallable<super::Unknown, (crate::wire::WireText,), Vec<super::Unknown>, super::IgnoredReturn>{self.0.borrow().f_err.clone()}
}


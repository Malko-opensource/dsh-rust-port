#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_CliRunOptions {
    identity: std::rc::Rc<()>,
    f_awaitsUser: super::MaybeMissing<bool>,
    f_onLine: super::MaybeMissing<super::NativeCallable<super::Unknown, (crate::public_types::S_df299fb9369b877a89a3271add35467eee681786abbf01db3056a9b9d2f25b3d, crate::wire::WireText,), Vec<super::Unknown>, super::IgnoredReturn>>,
}
#[derive(Clone)] pub struct T_CliRunOptions(std::rc::Rc<std::cell::RefCell<D_CliRunOptions>>);
impl T_CliRunOptions {
    pub fn new(f_awaitsUser: super::MaybeMissing<bool>, f_onLine: super::MaybeMissing<super::NativeCallable<super::Unknown, (crate::public_types::S_df299fb9369b877a89a3271add35467eee681786abbf01db3056a9b9d2f25b3d, crate::wire::WireText,), Vec<super::Unknown>, super::IgnoredReturn>>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_CliRunOptions{identity: std::rc::Rc::new(()), f_awaitsUser, f_onLine})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_awaitsUser(&self)->super::MaybeMissing<bool>{self.0.borrow().f_awaitsUser.clone()}
    pub fn f_onLine(&self)->super::MaybeMissing<super::NativeCallable<super::Unknown, (crate::public_types::S_df299fb9369b877a89a3271add35467eee681786abbf01db3056a9b9d2f25b3d, crate::wire::WireText,), Vec<super::Unknown>, super::IgnoredReturn>>{self.0.borrow().f_onLine.clone()}
}


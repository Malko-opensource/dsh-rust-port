#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct B_N_ScopedReplCompletion_0 {
    identity: std::rc::Rc<()>,
    f_value: super::Unknown,
}
#[derive(Clone)] pub struct N_ScopedReplCompletion_0(std::rc::Rc<std::cell::RefCell<B_N_ScopedReplCompletion_0>>);
impl N_ScopedReplCompletion_0 {
    pub fn new(f_value: super::Unknown)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_ScopedReplCompletion_0{identity: std::rc::Rc::new(()), f_value})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_value(&self)->super::Unknown{self.0.borrow().f_value.clone()}
    pub fn set_f_value(&self,value:super::Unknown){self.0.borrow_mut().f_value=value;}
}

pub type T_ScopedReplCompletion = super::MaybeUndefined<crate::public_types::port_scoped_repl_9615e0fb6dee::N_ScopedReplCompletion_0>;

struct D_ScopedReplScopesOptions {
    identity: std::rc::Rc<()>,
    f_strict: bool,
    f_onRedeclaration: super::MaybeMissing<super::NativeCallable<super::Unknown, (super::ReadonlyArray<crate::public_types::port_scoped_repl_9615e0fb6dee::T_ScopedReplRedeclaration>,), Vec<super::Unknown>, super::IgnoredReturn>>,
}
#[derive(Clone)] pub struct T_ScopedReplScopesOptions(std::rc::Rc<std::cell::RefCell<D_ScopedReplScopesOptions>>);
impl T_ScopedReplScopesOptions {
    pub fn new(f_strict: bool, f_onRedeclaration: super::MaybeMissing<super::NativeCallable<super::Unknown, (super::ReadonlyArray<crate::public_types::port_scoped_repl_9615e0fb6dee::T_ScopedReplRedeclaration>,), Vec<super::Unknown>, super::IgnoredReturn>>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_ScopedReplScopesOptions{identity: std::rc::Rc::new(()), f_strict, f_onRedeclaration})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_strict(&self)->bool{self.0.borrow().f_strict.clone()}
    pub fn set_f_strict(&self,value:bool){self.0.borrow_mut().f_strict=value;}
    pub fn f_onRedeclaration(&self)->super::MaybeMissing<super::NativeCallable<super::Unknown, (super::ReadonlyArray<crate::public_types::port_scoped_repl_9615e0fb6dee::T_ScopedReplRedeclaration>,), Vec<super::Unknown>, super::IgnoredReturn>>{self.0.borrow().f_onRedeclaration.clone()}
    pub fn set_f_onRedeclaration(&self,value:super::MaybeMissing<super::NativeCallable<super::Unknown, (super::ReadonlyArray<crate::public_types::port_scoped_repl_9615e0fb6dee::T_ScopedReplRedeclaration>,), Vec<super::Unknown>, super::IgnoredReturn>>){self.0.borrow_mut().f_onRedeclaration=value;}
}

struct D_ScopedReplRedeclaration {
    identity: std::rc::Rc<()>,
    f_name: crate::wire::WireText,
    f_previous: crate::contracts::port_scoped_repl_9615e0fb6dee::T_ScopedReplBindingKind,
    f_current: crate::contracts::port_scoped_repl_9615e0fb6dee::T_ScopedReplBindingKind,
}
#[derive(Clone)] pub struct T_ScopedReplRedeclaration(std::rc::Rc<std::cell::RefCell<D_ScopedReplRedeclaration>>);
impl T_ScopedReplRedeclaration {
    pub fn new(f_name: crate::wire::WireText, f_previous: crate::contracts::port_scoped_repl_9615e0fb6dee::T_ScopedReplBindingKind, f_current: crate::contracts::port_scoped_repl_9615e0fb6dee::T_ScopedReplBindingKind)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_ScopedReplRedeclaration{identity: std::rc::Rc::new(()), f_name, f_previous, f_current})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_name(&self)->crate::wire::WireText{self.0.borrow().f_name.clone()}
    pub fn set_f_name(&self,value:crate::wire::WireText){self.0.borrow_mut().f_name=value;}
    pub fn f_previous(&self)->crate::contracts::port_scoped_repl_9615e0fb6dee::T_ScopedReplBindingKind{self.0.borrow().f_previous.clone()}
    pub fn set_f_previous(&self,value:crate::contracts::port_scoped_repl_9615e0fb6dee::T_ScopedReplBindingKind){self.0.borrow_mut().f_previous=value;}
    pub fn f_current(&self)->crate::contracts::port_scoped_repl_9615e0fb6dee::T_ScopedReplBindingKind{self.0.borrow().f_current.clone()}
    pub fn set_f_current(&self,value:crate::contracts::port_scoped_repl_9615e0fb6dee::T_ScopedReplBindingKind){self.0.borrow_mut().f_current=value;}
}
pub struct F_ScopedReplRedeclaration {
    f_name: crate::wire::WireText,
    f_previous: crate::contracts::port_scoped_repl_9615e0fb6dee::T_ScopedReplBindingKind,
    f_current: crate::contracts::port_scoped_repl_9615e0fb6dee::T_ScopedReplBindingKind,
}
impl F_ScopedReplRedeclaration {
    pub fn new(f_name: crate::wire::WireText, f_previous: crate::contracts::port_scoped_repl_9615e0fb6dee::T_ScopedReplBindingKind, f_current: crate::contracts::port_scoped_repl_9615e0fb6dee::T_ScopedReplBindingKind)->Self{Self{f_name, f_previous, f_current}}
    pub fn f_name(&self)->&crate::wire::WireText{&self.f_name}
    pub fn f_previous(&self)->&crate::contracts::port_scoped_repl_9615e0fb6dee::T_ScopedReplBindingKind{&self.f_previous}
    pub fn f_current(&self)->&crate::contracts::port_scoped_repl_9615e0fb6dee::T_ScopedReplBindingKind{&self.f_current}
}


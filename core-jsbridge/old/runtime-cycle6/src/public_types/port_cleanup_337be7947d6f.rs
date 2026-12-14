#![allow(non_snake_case,non_camel_case_types,dead_code)]

pub type T_WarnFn = super::NativeCallable<super::Unknown, (crate::wire::WireText,), Vec<super::Unknown>, super::IgnoredReturn>;

struct D_SweepOptions {
    identity: std::rc::Rc<()>,
    f_roots: super::NativeArray<crate::public_types::port_cleanup_337be7947d6f::T_SweepRoot>,
    f_cutoffMs: f64,
    f_warn: crate::public_types::port_cleanup_337be7947d6f::T_WarnFn,
}
#[derive(Clone)] pub struct T_SweepOptions(std::rc::Rc<std::cell::RefCell<D_SweepOptions>>);
impl T_SweepOptions {
    pub fn new(f_roots: super::NativeArray<crate::public_types::port_cleanup_337be7947d6f::T_SweepRoot>, f_cutoffMs: f64, f_warn: crate::public_types::port_cleanup_337be7947d6f::T_WarnFn)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_SweepOptions{identity: std::rc::Rc::new(()), f_roots, f_cutoffMs, f_warn})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_roots(&self)->super::NativeArray<crate::public_types::port_cleanup_337be7947d6f::T_SweepRoot>{self.0.borrow().f_roots.clone()}
    pub fn set_f_roots(&self,value:super::NativeArray<crate::public_types::port_cleanup_337be7947d6f::T_SweepRoot>){self.0.borrow_mut().f_roots=value;}
    pub fn f_cutoffMs(&self)->f64{self.0.borrow().f_cutoffMs.clone()}
    pub fn set_f_cutoffMs(&self,value:f64){self.0.borrow_mut().f_cutoffMs=value;}
    pub fn f_warn(&self)->crate::public_types::port_cleanup_337be7947d6f::T_WarnFn{self.0.borrow().f_warn.clone()}
    pub fn set_f_warn(&self,value:crate::public_types::port_cleanup_337be7947d6f::T_WarnFn){self.0.borrow_mut().f_warn=value;}
}

struct D_SweepRoot {
    identity: std::rc::Rc<()>,
    f_path: crate::wire::WireText,
    f_pruneWhenEmpty: bool,
}
#[derive(Clone)] pub struct T_SweepRoot(std::rc::Rc<std::cell::RefCell<D_SweepRoot>>);
impl T_SweepRoot {
    pub fn new(f_path: crate::wire::WireText, f_pruneWhenEmpty: bool)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_SweepRoot{identity: std::rc::Rc::new(()), f_path, f_pruneWhenEmpty})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_path(&self)->crate::wire::WireText{self.0.borrow().f_path.clone()}
    pub fn set_f_path(&self,value:crate::wire::WireText){self.0.borrow_mut().f_path=value;}
    pub fn f_pruneWhenEmpty(&self)->bool{self.0.borrow().f_pruneWhenEmpty.clone()}
    pub fn set_f_pruneWhenEmpty(&self,value:bool){self.0.borrow_mut().f_pruneWhenEmpty=value;}
}
pub struct F_SweepRoot {
    f_path: crate::wire::WireText,
    f_pruneWhenEmpty: bool,
}
impl F_SweepRoot {
    pub fn new(f_path: crate::wire::WireText, f_pruneWhenEmpty: bool)->Self{Self{f_path, f_pruneWhenEmpty}}
    pub fn f_path(&self)->&crate::wire::WireText{&self.f_path}
    pub fn f_pruneWhenEmpty(&self)->&bool{&self.f_pruneWhenEmpty}
}


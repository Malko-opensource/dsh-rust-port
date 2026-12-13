#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_ToolSchemasSnapshot {
    identity: std::rc::Rc<()>,
    f_initial: super::NativeArray<super::Unknown>,
    f_changes: super::NativeArray<super::NativeArray<super::Unknown>>,
}
#[derive(Clone)] pub struct T_ToolSchemasSnapshot(std::rc::Rc<std::cell::RefCell<D_ToolSchemasSnapshot>>);
impl T_ToolSchemasSnapshot {
    pub fn new(f_initial: super::NativeArray<super::Unknown>, f_changes: super::NativeArray<super::NativeArray<super::Unknown>>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_ToolSchemasSnapshot{identity: std::rc::Rc::new(()), f_initial, f_changes})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_initial(&self)->super::NativeArray<super::Unknown>{self.0.borrow().f_initial.clone()}
    pub fn set_f_initial(&self,value:super::NativeArray<super::Unknown>){self.0.borrow_mut().f_initial=value;}
    pub fn f_changes(&self)->super::NativeArray<super::NativeArray<super::Unknown>>{self.0.borrow().f_changes.clone()}
    pub fn set_f_changes(&self,value:super::NativeArray<super::NativeArray<super::Unknown>>){self.0.borrow_mut().f_changes=value;}
}


#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_Config {
    identity: std::rc::Rc<()>,
    f_defaultProvider: super::Reader<super::M_get, crate::wire::WireText>,
    f_autoOrder: super::NativeArray<crate::wire::WireText>,
    f_language: super::Reader<super::M_get, crate::wire::WireText>,
}
#[derive(Clone)] pub struct T_Config(std::rc::Rc<std::cell::RefCell<D_Config>>);
impl T_Config {
    pub fn new(f_defaultProvider: super::Reader<super::M_get, crate::wire::WireText>, f_autoOrder: super::NativeArray<crate::wire::WireText>, f_language: super::Reader<super::M_get, crate::wire::WireText>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_Config{identity: std::rc::Rc::new(()), f_defaultProvider, f_autoOrder, f_language})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_defaultProvider(&self)->super::Reader<super::M_get, crate::wire::WireText>{self.0.borrow().f_defaultProvider.clone()}
    pub fn set_f_defaultProvider(&self,value:super::Reader<super::M_get, crate::wire::WireText>){self.0.borrow_mut().f_defaultProvider=value;}
    pub fn f_autoOrder(&self)->super::NativeArray<crate::wire::WireText>{self.0.borrow().f_autoOrder.clone()}
    pub fn set_f_autoOrder(&self,value:super::NativeArray<crate::wire::WireText>){self.0.borrow_mut().f_autoOrder=value;}
    pub fn f_language(&self)->super::Reader<super::M_get, crate::wire::WireText>{self.0.borrow().f_language.clone()}
    pub fn set_f_language(&self,value:super::Reader<super::M_get, crate::wire::WireText>){self.0.borrow_mut().f_language=value;}
}


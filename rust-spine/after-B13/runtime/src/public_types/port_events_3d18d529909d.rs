#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_DomainChangedPut {
    identity: std::rc::Rc<()>,
    f_domain: crate::wire::WireText,
    f_table: crate::wire::WireText,
    f_key: crate::wire::WireText,
    f_operation: crate::public_types::S_01d59b3863fc0edd62d83aba841bb95e17851fb1bedffd6cf40738cd618c46e3,
    f_value: super::Unknown,
}
#[derive(Clone)] pub struct T_DomainChangedPut(std::rc::Rc<std::cell::RefCell<D_DomainChangedPut>>);
impl T_DomainChangedPut {
    pub fn new(f_domain: crate::wire::WireText, f_table: crate::wire::WireText, f_key: crate::wire::WireText, f_operation: crate::public_types::S_01d59b3863fc0edd62d83aba841bb95e17851fb1bedffd6cf40738cd618c46e3, f_value: super::Unknown)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_DomainChangedPut{identity: std::rc::Rc::new(()), f_domain, f_table, f_key, f_operation, f_value})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_domain(&self)->crate::wire::WireText{self.0.borrow().f_domain.clone()}
    pub fn f_table(&self)->crate::wire::WireText{self.0.borrow().f_table.clone()}
    pub fn f_key(&self)->crate::wire::WireText{self.0.borrow().f_key.clone()}
    pub fn f_operation(&self)->crate::public_types::S_01d59b3863fc0edd62d83aba841bb95e17851fb1bedffd6cf40738cd618c46e3{self.0.borrow().f_operation.clone()}
    pub fn f_value(&self)->super::Unknown{self.0.borrow().f_value.clone()}
}

struct D_DomainChangedDeleted {
    identity: std::rc::Rc<()>,
    f_domain: crate::wire::WireText,
    f_table: crate::wire::WireText,
    f_key: crate::wire::WireText,
    f_operation: crate::public_types::S_6a193246962eebc875671451bef00437d6d84dd53afb7b9db6ff13d8dfe536df,
    f_value: super::MaybeMissing<std::convert::Infallible>,
}
#[derive(Clone)] pub struct T_DomainChangedDeleted(std::rc::Rc<std::cell::RefCell<D_DomainChangedDeleted>>);
impl T_DomainChangedDeleted {
    pub fn new(f_domain: crate::wire::WireText, f_table: crate::wire::WireText, f_key: crate::wire::WireText, f_operation: crate::public_types::S_6a193246962eebc875671451bef00437d6d84dd53afb7b9db6ff13d8dfe536df, f_value: super::MaybeMissing<std::convert::Infallible>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_DomainChangedDeleted{identity: std::rc::Rc::new(()), f_domain, f_table, f_key, f_operation, f_value})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_domain(&self)->crate::wire::WireText{self.0.borrow().f_domain.clone()}
    pub fn f_table(&self)->crate::wire::WireText{self.0.borrow().f_table.clone()}
    pub fn f_key(&self)->crate::wire::WireText{self.0.borrow().f_key.clone()}
    pub fn f_operation(&self)->crate::public_types::S_6a193246962eebc875671451bef00437d6d84dd53afb7b9db6ff13d8dfe536df{self.0.borrow().f_operation.clone()}
    pub fn f_value(&self)->super::MaybeMissing<std::convert::Infallible>{self.0.borrow().f_value.clone()}
}

#[derive(Clone)] pub enum U_DomainChanged_0 { V0(crate::public_types::port_events_3d18d529909d::T_DomainChangedPut), V1(crate::public_types::port_events_3d18d529909d::T_DomainChangedDeleted) }

pub type T_DomainChanged = crate::public_types::port_events_3d18d529909d::U_DomainChanged_0;


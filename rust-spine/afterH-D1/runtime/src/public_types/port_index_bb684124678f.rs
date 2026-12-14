#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_Config {
    identity: std::rc::Rc<()>,
    f_readWindowMax: super::MaybeMissing<f64>,
    f_persistedReadConcurrency: super::MaybeMissing<f64>,
    f_preparedSessionCacheSize: super::MaybeMissing<f64>,
    f_path: crate::wire::WireText,
    f_openAt: super::MaybeMissing<crate::contracts::port_index_bb684124678f::T_OpenAt>,
    f_journalMode: super::MaybeMissing<crate::contracts::port_schema_2e0d759ada2f::T_JournalMode>,
    f_defaultLimit: super::MaybeMissing<f64>,
    f_maxLimit: super::MaybeMissing<f64>,
    f_snippetChars: super::MaybeMissing<f64>,
}
#[derive(Clone)] pub struct T_Config(std::rc::Rc<std::cell::RefCell<D_Config>>);
impl T_Config {
    pub fn new(f_readWindowMax: super::MaybeMissing<f64>, f_persistedReadConcurrency: super::MaybeMissing<f64>, f_preparedSessionCacheSize: super::MaybeMissing<f64>, f_path: crate::wire::WireText, f_openAt: super::MaybeMissing<crate::contracts::port_index_bb684124678f::T_OpenAt>, f_journalMode: super::MaybeMissing<crate::contracts::port_schema_2e0d759ada2f::T_JournalMode>, f_defaultLimit: super::MaybeMissing<f64>, f_maxLimit: super::MaybeMissing<f64>, f_snippetChars: super::MaybeMissing<f64>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_Config{identity: std::rc::Rc::new(()), f_readWindowMax, f_persistedReadConcurrency, f_preparedSessionCacheSize, f_path, f_openAt, f_journalMode, f_defaultLimit, f_maxLimit, f_snippetChars})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_readWindowMax(&self)->super::MaybeMissing<f64>{self.0.borrow().f_readWindowMax.clone()}
    pub fn set_f_readWindowMax(&self,value:super::MaybeMissing<f64>){self.0.borrow_mut().f_readWindowMax=value;}
    pub fn f_persistedReadConcurrency(&self)->super::MaybeMissing<f64>{self.0.borrow().f_persistedReadConcurrency.clone()}
    pub fn set_f_persistedReadConcurrency(&self,value:super::MaybeMissing<f64>){self.0.borrow_mut().f_persistedReadConcurrency=value;}
    pub fn f_preparedSessionCacheSize(&self)->super::MaybeMissing<f64>{self.0.borrow().f_preparedSessionCacheSize.clone()}
    pub fn set_f_preparedSessionCacheSize(&self,value:super::MaybeMissing<f64>){self.0.borrow_mut().f_preparedSessionCacheSize=value;}
    pub fn f_path(&self)->crate::wire::WireText{self.0.borrow().f_path.clone()}
    pub fn set_f_path(&self,value:crate::wire::WireText){self.0.borrow_mut().f_path=value;}
    pub fn f_openAt(&self)->super::MaybeMissing<crate::contracts::port_index_bb684124678f::T_OpenAt>{self.0.borrow().f_openAt.clone()}
    pub fn set_f_openAt(&self,value:super::MaybeMissing<crate::contracts::port_index_bb684124678f::T_OpenAt>){self.0.borrow_mut().f_openAt=value;}
    pub fn f_journalMode(&self)->super::MaybeMissing<crate::contracts::port_schema_2e0d759ada2f::T_JournalMode>{self.0.borrow().f_journalMode.clone()}
    pub fn set_f_journalMode(&self,value:super::MaybeMissing<crate::contracts::port_schema_2e0d759ada2f::T_JournalMode>){self.0.borrow_mut().f_journalMode=value;}
    pub fn f_defaultLimit(&self)->super::MaybeMissing<f64>{self.0.borrow().f_defaultLimit.clone()}
    pub fn set_f_defaultLimit(&self,value:super::MaybeMissing<f64>){self.0.borrow_mut().f_defaultLimit=value;}
    pub fn f_maxLimit(&self)->super::MaybeMissing<f64>{self.0.borrow().f_maxLimit.clone()}
    pub fn set_f_maxLimit(&self,value:super::MaybeMissing<f64>){self.0.borrow_mut().f_maxLimit=value;}
    pub fn f_snippetChars(&self)->super::MaybeMissing<f64>{self.0.borrow().f_snippetChars.clone()}
    pub fn set_f_snippetChars(&self,value:super::MaybeMissing<f64>){self.0.borrow_mut().f_snippetChars=value;}
}
pub struct F_Config {
    f_readWindowMax: super::MaybeMissing<f64>,
    f_persistedReadConcurrency: super::MaybeMissing<f64>,
    f_preparedSessionCacheSize: super::MaybeMissing<f64>,
    f_path: crate::wire::WireText,
    f_openAt: super::MaybeMissing<crate::contracts::port_index_bb684124678f::T_OpenAt>,
    f_journalMode: super::MaybeMissing<crate::contracts::port_schema_2e0d759ada2f::T_JournalMode>,
    f_defaultLimit: super::MaybeMissing<f64>,
    f_maxLimit: super::MaybeMissing<f64>,
    f_snippetChars: super::MaybeMissing<f64>,
}
impl F_Config {
    pub fn new(f_readWindowMax: super::MaybeMissing<f64>, f_persistedReadConcurrency: super::MaybeMissing<f64>, f_preparedSessionCacheSize: super::MaybeMissing<f64>, f_path: crate::wire::WireText, f_openAt: super::MaybeMissing<crate::contracts::port_index_bb684124678f::T_OpenAt>, f_journalMode: super::MaybeMissing<crate::contracts::port_schema_2e0d759ada2f::T_JournalMode>, f_defaultLimit: super::MaybeMissing<f64>, f_maxLimit: super::MaybeMissing<f64>, f_snippetChars: super::MaybeMissing<f64>)->Self{Self{f_readWindowMax, f_persistedReadConcurrency, f_preparedSessionCacheSize, f_path, f_openAt, f_journalMode, f_defaultLimit, f_maxLimit, f_snippetChars}}
    pub fn f_readWindowMax(&self)->&super::MaybeMissing<f64>{&self.f_readWindowMax}
    pub fn f_persistedReadConcurrency(&self)->&super::MaybeMissing<f64>{&self.f_persistedReadConcurrency}
    pub fn f_preparedSessionCacheSize(&self)->&super::MaybeMissing<f64>{&self.f_preparedSessionCacheSize}
    pub fn f_path(&self)->&crate::wire::WireText{&self.f_path}
    pub fn f_openAt(&self)->&super::MaybeMissing<crate::contracts::port_index_bb684124678f::T_OpenAt>{&self.f_openAt}
    pub fn f_journalMode(&self)->&super::MaybeMissing<crate::contracts::port_schema_2e0d759ada2f::T_JournalMode>{&self.f_journalMode}
    pub fn f_defaultLimit(&self)->&super::MaybeMissing<f64>{&self.f_defaultLimit}
    pub fn f_maxLimit(&self)->&super::MaybeMissing<f64>{&self.f_maxLimit}
    pub fn f_snippetChars(&self)->&super::MaybeMissing<f64>{&self.f_snippetChars}
}


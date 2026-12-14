#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_Config {
    identity: std::rc::Rc<()>,
    f_count: super::Reader<super::M_get, f64>,
    f_searchRequestsPerSecond: super::Reader<super::M_get, f64>,
    f_sendOriginalQuestion: super::Reader<super::M_get, bool>,
    f_searchBilling: super::Reader<super::M_get, crate::public_types::S_26b87a435764a3d5b49e5e9ddf7aa21efca856c55e3b6ab7f110717a398afb67>,
    f_fetchBilling: super::Reader<super::M_get, crate::public_types::S_26b87a435764a3d5b49e5e9ddf7aa21efca856c55e3b6ab7f110717a398afb67>,
    f_searchBaseURL: super::Reader<super::M_get, super::MaybeUndefined<crate::wire::WireText>>,
    f_searchApiKeyEnv: super::Reader<super::M_get, super::MaybeUndefined<crate::wire::WireText>>,
    f_fetchBaseURL: super::Reader<super::M_get, super::MaybeUndefined<crate::wire::WireText>>,
    f_fetchApiKeyEnv: super::Reader<super::M_get, super::MaybeUndefined<crate::wire::WireText>>,
}
#[derive(Clone)] pub struct T_Config(std::rc::Rc<std::cell::RefCell<D_Config>>);
impl T_Config {
    pub fn new(f_count: super::Reader<super::M_get, f64>, f_searchRequestsPerSecond: super::Reader<super::M_get, f64>, f_sendOriginalQuestion: super::Reader<super::M_get, bool>, f_searchBilling: super::Reader<super::M_get, crate::public_types::S_26b87a435764a3d5b49e5e9ddf7aa21efca856c55e3b6ab7f110717a398afb67>, f_fetchBilling: super::Reader<super::M_get, crate::public_types::S_26b87a435764a3d5b49e5e9ddf7aa21efca856c55e3b6ab7f110717a398afb67>, f_searchBaseURL: super::Reader<super::M_get, super::MaybeUndefined<crate::wire::WireText>>, f_searchApiKeyEnv: super::Reader<super::M_get, super::MaybeUndefined<crate::wire::WireText>>, f_fetchBaseURL: super::Reader<super::M_get, super::MaybeUndefined<crate::wire::WireText>>, f_fetchApiKeyEnv: super::Reader<super::M_get, super::MaybeUndefined<crate::wire::WireText>>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_Config{identity: std::rc::Rc::new(()), f_count, f_searchRequestsPerSecond, f_sendOriginalQuestion, f_searchBilling, f_fetchBilling, f_searchBaseURL, f_searchApiKeyEnv, f_fetchBaseURL, f_fetchApiKeyEnv})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_count(&self)->super::Reader<super::M_get, f64>{self.0.borrow().f_count.clone()}
    pub fn set_f_count(&self,value:super::Reader<super::M_get, f64>){self.0.borrow_mut().f_count=value;}
    pub fn f_searchRequestsPerSecond(&self)->super::Reader<super::M_get, f64>{self.0.borrow().f_searchRequestsPerSecond.clone()}
    pub fn set_f_searchRequestsPerSecond(&self,value:super::Reader<super::M_get, f64>){self.0.borrow_mut().f_searchRequestsPerSecond=value;}
    pub fn f_sendOriginalQuestion(&self)->super::Reader<super::M_get, bool>{self.0.borrow().f_sendOriginalQuestion.clone()}
    pub fn set_f_sendOriginalQuestion(&self,value:super::Reader<super::M_get, bool>){self.0.borrow_mut().f_sendOriginalQuestion=value;}
    pub fn f_searchBilling(&self)->super::Reader<super::M_get, crate::public_types::S_26b87a435764a3d5b49e5e9ddf7aa21efca856c55e3b6ab7f110717a398afb67>{self.0.borrow().f_searchBilling.clone()}
    pub fn set_f_searchBilling(&self,value:super::Reader<super::M_get, crate::public_types::S_26b87a435764a3d5b49e5e9ddf7aa21efca856c55e3b6ab7f110717a398afb67>){self.0.borrow_mut().f_searchBilling=value;}
    pub fn f_fetchBilling(&self)->super::Reader<super::M_get, crate::public_types::S_26b87a435764a3d5b49e5e9ddf7aa21efca856c55e3b6ab7f110717a398afb67>{self.0.borrow().f_fetchBilling.clone()}
    pub fn set_f_fetchBilling(&self,value:super::Reader<super::M_get, crate::public_types::S_26b87a435764a3d5b49e5e9ddf7aa21efca856c55e3b6ab7f110717a398afb67>){self.0.borrow_mut().f_fetchBilling=value;}
    pub fn f_searchBaseURL(&self)->super::Reader<super::M_get, super::MaybeUndefined<crate::wire::WireText>>{self.0.borrow().f_searchBaseURL.clone()}
    pub fn set_f_searchBaseURL(&self,value:super::Reader<super::M_get, super::MaybeUndefined<crate::wire::WireText>>){self.0.borrow_mut().f_searchBaseURL=value;}
    pub fn f_searchApiKeyEnv(&self)->super::Reader<super::M_get, super::MaybeUndefined<crate::wire::WireText>>{self.0.borrow().f_searchApiKeyEnv.clone()}
    pub fn set_f_searchApiKeyEnv(&self,value:super::Reader<super::M_get, super::MaybeUndefined<crate::wire::WireText>>){self.0.borrow_mut().f_searchApiKeyEnv=value;}
    pub fn f_fetchBaseURL(&self)->super::Reader<super::M_get, super::MaybeUndefined<crate::wire::WireText>>{self.0.borrow().f_fetchBaseURL.clone()}
    pub fn set_f_fetchBaseURL(&self,value:super::Reader<super::M_get, super::MaybeUndefined<crate::wire::WireText>>){self.0.borrow_mut().f_fetchBaseURL=value;}
    pub fn f_fetchApiKeyEnv(&self)->super::Reader<super::M_get, super::MaybeUndefined<crate::wire::WireText>>{self.0.borrow().f_fetchApiKeyEnv.clone()}
    pub fn set_f_fetchApiKeyEnv(&self,value:super::Reader<super::M_get, super::MaybeUndefined<crate::wire::WireText>>){self.0.borrow_mut().f_fetchApiKeyEnv=value;}
}


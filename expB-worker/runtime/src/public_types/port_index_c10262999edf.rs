#![allow(non_snake_case,non_camel_case_types,dead_code)]

pub use crate::public_types::port_chat_settings_0ce554050422::T_ChatSettings as T_ChatSettings;

struct D_Config {
    identity: std::rc::Rc<()>,
    f_transcriptView: super::Reader<super::M_get, super::MaybeUndefined<super::Nullable<crate::public_types::S_f1b993379b8846ed8156d0fcfac0a30afceefd067320d355c8e3b6fd44d556f9>>>,
    f_collapseTiming: super::Reader<super::M_get, crate::contracts::port_chat_settings_0ce554050422::T_CollapseTiming>,
    f_foldedReplies: super::Reader<super::M_get, crate::contracts::port_chat_settings_0ce554050422::T_FoldedReplies>,
    f_performanceUsage: super::Reader<super::M_get, crate::contracts::port_chat_settings_0ce554050422::T_PerformanceUsageMode>,
    f_linkOpening: super::Reader<super::M_get, crate::contracts::port_chat_settings_0ce554050422::T_LinkOpening>,
}
#[derive(Clone)] pub struct T_Config(std::rc::Rc<std::cell::RefCell<D_Config>>);
impl T_Config {
    pub fn new(f_transcriptView: super::Reader<super::M_get, super::MaybeUndefined<super::Nullable<crate::public_types::S_f1b993379b8846ed8156d0fcfac0a30afceefd067320d355c8e3b6fd44d556f9>>>, f_collapseTiming: super::Reader<super::M_get, crate::contracts::port_chat_settings_0ce554050422::T_CollapseTiming>, f_foldedReplies: super::Reader<super::M_get, crate::contracts::port_chat_settings_0ce554050422::T_FoldedReplies>, f_performanceUsage: super::Reader<super::M_get, crate::contracts::port_chat_settings_0ce554050422::T_PerformanceUsageMode>, f_linkOpening: super::Reader<super::M_get, crate::contracts::port_chat_settings_0ce554050422::T_LinkOpening>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_Config{identity: std::rc::Rc::new(()), f_transcriptView, f_collapseTiming, f_foldedReplies, f_performanceUsage, f_linkOpening})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_transcriptView(&self)->super::Reader<super::M_get, super::MaybeUndefined<super::Nullable<crate::public_types::S_f1b993379b8846ed8156d0fcfac0a30afceefd067320d355c8e3b6fd44d556f9>>>{self.0.borrow().f_transcriptView.clone()}
    pub fn set_f_transcriptView(&self,value:super::Reader<super::M_get, super::MaybeUndefined<super::Nullable<crate::public_types::S_f1b993379b8846ed8156d0fcfac0a30afceefd067320d355c8e3b6fd44d556f9>>>){self.0.borrow_mut().f_transcriptView=value;}
    pub fn f_collapseTiming(&self)->super::Reader<super::M_get, crate::contracts::port_chat_settings_0ce554050422::T_CollapseTiming>{self.0.borrow().f_collapseTiming.clone()}
    pub fn set_f_collapseTiming(&self,value:super::Reader<super::M_get, crate::contracts::port_chat_settings_0ce554050422::T_CollapseTiming>){self.0.borrow_mut().f_collapseTiming=value;}
    pub fn f_foldedReplies(&self)->super::Reader<super::M_get, crate::contracts::port_chat_settings_0ce554050422::T_FoldedReplies>{self.0.borrow().f_foldedReplies.clone()}
    pub fn set_f_foldedReplies(&self,value:super::Reader<super::M_get, crate::contracts::port_chat_settings_0ce554050422::T_FoldedReplies>){self.0.borrow_mut().f_foldedReplies=value;}
    pub fn f_performanceUsage(&self)->super::Reader<super::M_get, crate::contracts::port_chat_settings_0ce554050422::T_PerformanceUsageMode>{self.0.borrow().f_performanceUsage.clone()}
    pub fn set_f_performanceUsage(&self,value:super::Reader<super::M_get, crate::contracts::port_chat_settings_0ce554050422::T_PerformanceUsageMode>){self.0.borrow_mut().f_performanceUsage=value;}
    pub fn f_linkOpening(&self)->super::Reader<super::M_get, crate::contracts::port_chat_settings_0ce554050422::T_LinkOpening>{self.0.borrow().f_linkOpening.clone()}
    pub fn set_f_linkOpening(&self,value:super::Reader<super::M_get, crate::contracts::port_chat_settings_0ce554050422::T_LinkOpening>){self.0.borrow_mut().f_linkOpening=value;}
}


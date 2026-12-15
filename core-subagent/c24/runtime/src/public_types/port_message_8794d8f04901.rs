#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_AssistantProviderMetadata {
    identity: std::rc::Rc<()>,
    f_provider: crate::wire::WireText,
    f_model: crate::wire::WireText,
    f_replayState: super::MaybeMissing<super::Unknown>,
}
#[derive(Clone)] pub struct T_AssistantProviderMetadata(std::rc::Rc<std::cell::RefCell<D_AssistantProviderMetadata>>);
impl T_AssistantProviderMetadata {
    pub fn new(f_provider: crate::wire::WireText, f_model: crate::wire::WireText, f_replayState: super::MaybeMissing<super::Unknown>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_AssistantProviderMetadata{identity: std::rc::Rc::new(()), f_provider, f_model, f_replayState})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_provider(&self)->crate::wire::WireText{self.0.borrow().f_provider.clone()}
    pub fn set_f_provider(&self,value:crate::wire::WireText){self.0.borrow_mut().f_provider=value;}
    pub fn f_model(&self)->crate::wire::WireText{self.0.borrow().f_model.clone()}
    pub fn set_f_model(&self,value:crate::wire::WireText){self.0.borrow_mut().f_model=value;}
    pub fn f_replayState(&self)->super::MaybeMissing<super::Unknown>{self.0.borrow().f_replayState.clone()}
    pub fn set_f_replayState(&self,value:super::MaybeMissing<super::Unknown>){self.0.borrow_mut().f_replayState=value;}
}

struct D_ModelMessageSource {
    identity: std::rc::Rc<()>,
    f_provider: crate::wire::WireText,
    f_model: crate::wire::WireText,
    f_replayState: super::MaybeMissing<super::Unknown>,
    f_kind: crate::public_types::S_a4226181b332f1e7cbc54d4dda0cf4e3b97144f956dae03d821293807132132d,
}
#[derive(Clone)] pub struct T_ModelMessageSource(std::rc::Rc<std::cell::RefCell<D_ModelMessageSource>>);
impl T_ModelMessageSource {
    pub fn new(f_provider: crate::wire::WireText, f_model: crate::wire::WireText, f_replayState: super::MaybeMissing<super::Unknown>, f_kind: crate::public_types::S_a4226181b332f1e7cbc54d4dda0cf4e3b97144f956dae03d821293807132132d)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_ModelMessageSource{identity: std::rc::Rc::new(()), f_provider, f_model, f_replayState, f_kind})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_provider(&self)->crate::wire::WireText{self.0.borrow().f_provider.clone()}
    pub fn set_f_provider(&self,value:crate::wire::WireText){self.0.borrow_mut().f_provider=value;}
    pub fn f_model(&self)->crate::wire::WireText{self.0.borrow().f_model.clone()}
    pub fn set_f_model(&self,value:crate::wire::WireText){self.0.borrow_mut().f_model=value;}
    pub fn f_replayState(&self)->super::MaybeMissing<super::Unknown>{self.0.borrow().f_replayState.clone()}
    pub fn set_f_replayState(&self,value:super::MaybeMissing<super::Unknown>){self.0.borrow_mut().f_replayState=value;}
    pub fn f_kind(&self)->crate::public_types::S_a4226181b332f1e7cbc54d4dda0cf4e3b97144f956dae03d821293807132132d{self.0.borrow().f_kind.clone()}
    pub fn set_f_kind(&self,value:crate::public_types::S_a4226181b332f1e7cbc54d4dda0cf4e3b97144f956dae03d821293807132132d){self.0.borrow_mut().f_kind=value;}
}


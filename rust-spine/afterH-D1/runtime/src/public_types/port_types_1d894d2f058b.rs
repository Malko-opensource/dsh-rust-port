#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_TranslationRequestRecord {
    identity: std::rc::Rc<()>,
    f_provider: crate::wire::WireText,
    f_text: crate::wire::WireText,
    f_sourceLanguage: crate::wire::WireText,
    f_targetLanguage: crate::wire::WireText,
    f_recipe: crate::wire::WireText,
    f_metadata: super::MaybeMissing<super::Dictionary<super::Unknown>>,
}
#[derive(Clone)] pub struct T_TranslationRequestRecord(std::rc::Rc<std::cell::RefCell<D_TranslationRequestRecord>>);
impl T_TranslationRequestRecord {
    pub fn new(f_provider: crate::wire::WireText, f_text: crate::wire::WireText, f_sourceLanguage: crate::wire::WireText, f_targetLanguage: crate::wire::WireText, f_recipe: crate::wire::WireText, f_metadata: super::MaybeMissing<super::Dictionary<super::Unknown>>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_TranslationRequestRecord{identity: std::rc::Rc::new(()), f_provider, f_text, f_sourceLanguage, f_targetLanguage, f_recipe, f_metadata})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_provider(&self)->crate::wire::WireText{self.0.borrow().f_provider.clone()}
    pub fn f_text(&self)->crate::wire::WireText{self.0.borrow().f_text.clone()}
    pub fn f_sourceLanguage(&self)->crate::wire::WireText{self.0.borrow().f_sourceLanguage.clone()}
    pub fn f_targetLanguage(&self)->crate::wire::WireText{self.0.borrow().f_targetLanguage.clone()}
    pub fn f_recipe(&self)->crate::wire::WireText{self.0.borrow().f_recipe.clone()}
    pub fn f_metadata(&self)->super::MaybeMissing<super::Dictionary<super::Unknown>>{self.0.borrow().f_metadata.clone()}
}


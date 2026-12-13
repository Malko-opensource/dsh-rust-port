#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_ToolProviderResult {
    identity: std::rc::Rc<()>,
    f_schemas: super::ReadonlyArray<crate::public_types::port_types_bc0471a62bde::T_ToolSchema>,
    f_knownNames: super::MaybeMissing<super::ReadonlyArray<crate::wire::WireText>>,
}
#[derive(Clone)] pub struct T_ToolProviderResult(std::rc::Rc<std::cell::RefCell<D_ToolProviderResult>>);
impl T_ToolProviderResult {
    pub fn new(f_schemas: super::ReadonlyArray<crate::public_types::port_types_bc0471a62bde::T_ToolSchema>, f_knownNames: super::MaybeMissing<super::ReadonlyArray<crate::wire::WireText>>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_ToolProviderResult{identity: std::rc::Rc::new(()), f_schemas, f_knownNames})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_schemas(&self)->super::ReadonlyArray<crate::public_types::port_types_bc0471a62bde::T_ToolSchema>{self.0.borrow().f_schemas.clone()}
    pub fn f_knownNames(&self)->super::MaybeMissing<super::ReadonlyArray<crate::wire::WireText>>{self.0.borrow().f_knownNames.clone()}
}

struct D_PromptPresentation {
    identity: std::rc::Rc<()>,
    f_sections: super::NativeArray<crate::public_types::port_index_e2798c556958::T_AssembledSection>,
    f_contexts: super::NativeArray<crate::public_types::port_index_e2798c556958::T_AssembledContext>,
    f_variables: super::Dictionary<super::MaybeUndefined<crate::wire::WireText>>,
}
#[derive(Clone)] pub struct T_PromptPresentation(std::rc::Rc<std::cell::RefCell<D_PromptPresentation>>);
impl T_PromptPresentation {
    pub fn new(f_sections: super::NativeArray<crate::public_types::port_index_e2798c556958::T_AssembledSection>, f_contexts: super::NativeArray<crate::public_types::port_index_e2798c556958::T_AssembledContext>, f_variables: super::Dictionary<super::MaybeUndefined<crate::wire::WireText>>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_PromptPresentation{identity: std::rc::Rc::new(()), f_sections, f_contexts, f_variables})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_sections(&self)->super::NativeArray<crate::public_types::port_index_e2798c556958::T_AssembledSection>{self.0.borrow().f_sections.clone()}
    pub fn set_f_sections(&self,value:super::NativeArray<crate::public_types::port_index_e2798c556958::T_AssembledSection>){self.0.borrow_mut().f_sections=value;}
    pub fn f_contexts(&self)->super::NativeArray<crate::public_types::port_index_e2798c556958::T_AssembledContext>{self.0.borrow().f_contexts.clone()}
    pub fn set_f_contexts(&self,value:super::NativeArray<crate::public_types::port_index_e2798c556958::T_AssembledContext>){self.0.borrow_mut().f_contexts=value;}
    pub fn f_variables(&self)->super::Dictionary<super::MaybeUndefined<crate::wire::WireText>>{self.0.borrow().f_variables.clone()}
    pub fn set_f_variables(&self,value:super::Dictionary<super::MaybeUndefined<crate::wire::WireText>>){self.0.borrow_mut().f_variables=value;}
}

struct D_AssembledSection {
    identity: std::rc::Rc<()>,
    f_complete: super::MaybeMissing<bool>,
    f_replacement: super::MaybeMissing<crate::wire::WireText>,
    f_retire: super::MaybeMissing<bool>,
    f_order: f64,
    f_name: crate::wire::WireText,
    f_text: crate::wire::WireText,
    f_interpolate: super::MaybeMissing<bool>,
}
#[derive(Clone)] pub struct T_AssembledSection(std::rc::Rc<std::cell::RefCell<D_AssembledSection>>);
impl T_AssembledSection {
    pub fn new(f_complete: super::MaybeMissing<bool>, f_replacement: super::MaybeMissing<crate::wire::WireText>, f_retire: super::MaybeMissing<bool>, f_order: f64, f_name: crate::wire::WireText, f_text: crate::wire::WireText, f_interpolate: super::MaybeMissing<bool>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_AssembledSection{identity: std::rc::Rc::new(()), f_complete, f_replacement, f_retire, f_order, f_name, f_text, f_interpolate})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_complete(&self)->super::MaybeMissing<bool>{self.0.borrow().f_complete.clone()}
    pub fn set_f_complete(&self,value:super::MaybeMissing<bool>){self.0.borrow_mut().f_complete=value;}
    pub fn f_replacement(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_replacement.clone()}
    pub fn set_f_replacement(&self,value:super::MaybeMissing<crate::wire::WireText>){self.0.borrow_mut().f_replacement=value;}
    pub fn f_retire(&self)->super::MaybeMissing<bool>{self.0.borrow().f_retire.clone()}
    pub fn set_f_retire(&self,value:super::MaybeMissing<bool>){self.0.borrow_mut().f_retire=value;}
    pub fn f_order(&self)->f64{self.0.borrow().f_order.clone()}
    pub fn set_f_order(&self,value:f64){self.0.borrow_mut().f_order=value;}
    pub fn f_name(&self)->crate::wire::WireText{self.0.borrow().f_name.clone()}
    pub fn set_f_name(&self,value:crate::wire::WireText){self.0.borrow_mut().f_name=value;}
    pub fn f_text(&self)->crate::wire::WireText{self.0.borrow().f_text.clone()}
    pub fn set_f_text(&self,value:crate::wire::WireText){self.0.borrow_mut().f_text=value;}
    pub fn f_interpolate(&self)->super::MaybeMissing<bool>{self.0.borrow().f_interpolate.clone()}
    pub fn set_f_interpolate(&self,value:super::MaybeMissing<bool>){self.0.borrow_mut().f_interpolate=value;}
}
pub struct F_AssembledSection {
    f_complete: super::MaybeMissing<bool>,
    f_replacement: super::MaybeMissing<crate::wire::WireText>,
    f_retire: super::MaybeMissing<bool>,
    f_order: f64,
    f_name: crate::wire::WireText,
    f_text: crate::wire::WireText,
    f_interpolate: super::MaybeMissing<bool>,
}
impl F_AssembledSection {
    pub fn new(f_complete: super::MaybeMissing<bool>, f_replacement: super::MaybeMissing<crate::wire::WireText>, f_retire: super::MaybeMissing<bool>, f_order: f64, f_name: crate::wire::WireText, f_text: crate::wire::WireText, f_interpolate: super::MaybeMissing<bool>)->Self{Self{f_complete, f_replacement, f_retire, f_order, f_name, f_text, f_interpolate}}
    pub fn f_complete(&self)->&super::MaybeMissing<bool>{&self.f_complete}
    pub fn f_replacement(&self)->&super::MaybeMissing<crate::wire::WireText>{&self.f_replacement}
    pub fn f_retire(&self)->&super::MaybeMissing<bool>{&self.f_retire}
    pub fn f_order(&self)->&f64{&self.f_order}
    pub fn f_name(&self)->&crate::wire::WireText{&self.f_name}
    pub fn f_text(&self)->&crate::wire::WireText{&self.f_text}
    pub fn f_interpolate(&self)->&super::MaybeMissing<bool>{&self.f_interpolate}
}

struct D_AssembledContext {
    identity: std::rc::Rc<()>,
    f_name: crate::wire::WireText,
    f_text: crate::wire::WireText,
    f_interpolate: super::MaybeMissing<bool>,
}
#[derive(Clone)] pub struct T_AssembledContext(std::rc::Rc<std::cell::RefCell<D_AssembledContext>>);
impl T_AssembledContext {
    pub fn new(f_name: crate::wire::WireText, f_text: crate::wire::WireText, f_interpolate: super::MaybeMissing<bool>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_AssembledContext{identity: std::rc::Rc::new(()), f_name, f_text, f_interpolate})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_name(&self)->crate::wire::WireText{self.0.borrow().f_name.clone()}
    pub fn set_f_name(&self,value:crate::wire::WireText){self.0.borrow_mut().f_name=value;}
    pub fn f_text(&self)->crate::wire::WireText{self.0.borrow().f_text.clone()}
    pub fn set_f_text(&self,value:crate::wire::WireText){self.0.borrow_mut().f_text=value;}
    pub fn f_interpolate(&self)->super::MaybeMissing<bool>{self.0.borrow().f_interpolate.clone()}
    pub fn set_f_interpolate(&self,value:super::MaybeMissing<bool>){self.0.borrow_mut().f_interpolate=value;}
}
pub struct F_AssembledContext {
    f_name: crate::wire::WireText,
    f_text: crate::wire::WireText,
    f_interpolate: super::MaybeMissing<bool>,
}
impl F_AssembledContext {
    pub fn new(f_name: crate::wire::WireText, f_text: crate::wire::WireText, f_interpolate: super::MaybeMissing<bool>)->Self{Self{f_name, f_text, f_interpolate}}
    pub fn f_name(&self)->&crate::wire::WireText{&self.f_name}
    pub fn f_text(&self)->&crate::wire::WireText{&self.f_text}
    pub fn f_interpolate(&self)->&super::MaybeMissing<bool>{&self.f_interpolate}
}


#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_GenerateOptions {
    identity: std::rc::Rc<()>,
    f_sources: super::ReadonlyArray<crate::public_types::port_sources_9ecdc296998a::T_Source>,
    f_cacheDir: crate::wire::WireText,
    f_registry: crate::wire::WireText,
    f_recordRegistry: bool,
    f_githubToken: super::MaybeMissing<crate::wire::WireText>,
    f_title: crate::wire::WireText,
    f_description: super::MaybeMissing<crate::wire::WireText>,
    f_inlineIconBytes: f64,
    f_limits: crate::public_types::port_fetchers_872f4ea69c51::T_FetchLimits,
    f_concurrency: f64,
    f_warn: super::NativeCallable<super::Unknown, (crate::wire::WireText,), Vec<super::Unknown>, super::IgnoredReturn>,
    f_gitTransports: super::MaybeMissing<crate::public_types::port_fetchers_872f4ea69c51::T_GitTransports>,
}
#[derive(Clone)] pub struct T_GenerateOptions(std::rc::Rc<std::cell::RefCell<D_GenerateOptions>>);
impl T_GenerateOptions {
    pub fn new(f_sources: super::ReadonlyArray<crate::public_types::port_sources_9ecdc296998a::T_Source>, f_cacheDir: crate::wire::WireText, f_registry: crate::wire::WireText, f_recordRegistry: bool, f_githubToken: super::MaybeMissing<crate::wire::WireText>, f_title: crate::wire::WireText, f_description: super::MaybeMissing<crate::wire::WireText>, f_inlineIconBytes: f64, f_limits: crate::public_types::port_fetchers_872f4ea69c51::T_FetchLimits, f_concurrency: f64, f_warn: super::NativeCallable<super::Unknown, (crate::wire::WireText,), Vec<super::Unknown>, super::IgnoredReturn>, f_gitTransports: super::MaybeMissing<crate::public_types::port_fetchers_872f4ea69c51::T_GitTransports>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_GenerateOptions{identity: std::rc::Rc::new(()), f_sources, f_cacheDir, f_registry, f_recordRegistry, f_githubToken, f_title, f_description, f_inlineIconBytes, f_limits, f_concurrency, f_warn, f_gitTransports})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_sources(&self)->super::ReadonlyArray<crate::public_types::port_sources_9ecdc296998a::T_Source>{self.0.borrow().f_sources.clone()}
    pub fn f_cacheDir(&self)->crate::wire::WireText{self.0.borrow().f_cacheDir.clone()}
    pub fn f_registry(&self)->crate::wire::WireText{self.0.borrow().f_registry.clone()}
    pub fn f_recordRegistry(&self)->bool{self.0.borrow().f_recordRegistry.clone()}
    pub fn f_githubToken(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_githubToken.clone()}
    pub fn f_title(&self)->crate::wire::WireText{self.0.borrow().f_title.clone()}
    pub fn f_description(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_description.clone()}
    pub fn f_inlineIconBytes(&self)->f64{self.0.borrow().f_inlineIconBytes.clone()}
    pub fn f_limits(&self)->crate::public_types::port_fetchers_872f4ea69c51::T_FetchLimits{self.0.borrow().f_limits.clone()}
    pub fn f_concurrency(&self)->f64{self.0.borrow().f_concurrency.clone()}
    pub fn f_warn(&self)->super::NativeCallable<super::Unknown, (crate::wire::WireText,), Vec<super::Unknown>, super::IgnoredReturn>{self.0.borrow().f_warn.clone()}
    pub fn f_gitTransports(&self)->super::MaybeMissing<crate::public_types::port_fetchers_872f4ea69c51::T_GitTransports>{self.0.borrow().f_gitTransports.clone()}
}


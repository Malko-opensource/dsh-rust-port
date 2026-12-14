#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_MountArgs {
    identity: std::rc::Rc<()>,
    f_plugin: super::MaybeMissing<crate::wire::WireText>,
    f_surface: super::MaybeMissing<crate::wire::WireText>,
    f_component: crate::public_types::S_4e286c0bd9e208be39219b3cf3f1639a3409df79fcafc4f9c1554543350b2dd0,
    f_requestId: super::MaybeMissing<crate::wire::WireText>,
    f_props: super::MaybeMissing<super::ReadonlyDictionary<super::Unknown>>,
}
#[derive(Clone)] pub struct T_MountArgs(std::rc::Rc<std::cell::RefCell<D_MountArgs>>);
impl T_MountArgs {
    pub fn new(f_plugin: super::MaybeMissing<crate::wire::WireText>, f_surface: super::MaybeMissing<crate::wire::WireText>, f_component: crate::public_types::S_4e286c0bd9e208be39219b3cf3f1639a3409df79fcafc4f9c1554543350b2dd0, f_requestId: super::MaybeMissing<crate::wire::WireText>, f_props: super::MaybeMissing<super::ReadonlyDictionary<super::Unknown>>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_MountArgs{identity: std::rc::Rc::new(()), f_plugin, f_surface, f_component, f_requestId, f_props})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_plugin(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_plugin.clone()}
    pub fn f_surface(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_surface.clone()}
    pub fn f_component(&self)->crate::public_types::S_4e286c0bd9e208be39219b3cf3f1639a3409df79fcafc4f9c1554543350b2dd0{self.0.borrow().f_component.clone()}
    pub fn f_requestId(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_requestId.clone()}
    pub fn f_props(&self)->super::MaybeMissing<super::ReadonlyDictionary<super::Unknown>>{self.0.borrow().f_props.clone()}
}


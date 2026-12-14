#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_BuildOutputLoad {
    identity: std::rc::Rc<()>,
    f_file: crate::wire::WireText,
    f_importers: super::ReadonlyArray<crate::public_types::port_build_output_guard_231caa2c5e13::T_BuildOutputImporter>,
    f_source: super::MaybeUndefined<crate::wire::WireText>,
}
#[derive(Clone)] pub struct T_BuildOutputLoad(std::rc::Rc<std::cell::RefCell<D_BuildOutputLoad>>);
impl T_BuildOutputLoad {
    pub fn new(f_file: crate::wire::WireText, f_importers: super::ReadonlyArray<crate::public_types::port_build_output_guard_231caa2c5e13::T_BuildOutputImporter>, f_source: super::MaybeUndefined<crate::wire::WireText>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_BuildOutputLoad{identity: std::rc::Rc::new(()), f_file, f_importers, f_source})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_file(&self)->crate::wire::WireText{self.0.borrow().f_file.clone()}
    pub fn f_importers(&self)->super::ReadonlyArray<crate::public_types::port_build_output_guard_231caa2c5e13::T_BuildOutputImporter>{self.0.borrow().f_importers.clone()}
    pub fn f_source(&self)->super::MaybeUndefined<crate::wire::WireText>{self.0.borrow().f_source.clone()}
}
pub struct F_BuildOutputLoad {
    f_file: crate::wire::WireText,
    f_importers: super::FrozenArray<super::Snapshot<crate::public_types::port_build_output_guard_231caa2c5e13::F_BuildOutputImporter>>,
    f_source: super::MaybeUndefined<crate::wire::WireText>,
}
impl F_BuildOutputLoad {
    pub fn new(f_file: crate::wire::WireText, f_importers: super::FrozenArray<super::Snapshot<crate::public_types::port_build_output_guard_231caa2c5e13::F_BuildOutputImporter>>, f_source: super::MaybeUndefined<crate::wire::WireText>)->Self{Self{f_file, f_importers, f_source}}
    pub fn f_file(&self)->&crate::wire::WireText{&self.f_file}
    pub fn f_importers(&self)->&super::FrozenArray<super::Snapshot<crate::public_types::port_build_output_guard_231caa2c5e13::F_BuildOutputImporter>>{&self.f_importers}
    pub fn f_source(&self)->&super::MaybeUndefined<crate::wire::WireText>{&self.f_source}
}

struct D_BuildOutputImporter {
    identity: std::rc::Rc<()>,
    f_file: crate::wire::WireText,
    f_specifier: crate::wire::WireText,
}
#[derive(Clone)] pub struct T_BuildOutputImporter(std::rc::Rc<std::cell::RefCell<D_BuildOutputImporter>>);
impl T_BuildOutputImporter {
    pub fn new(f_file: crate::wire::WireText, f_specifier: crate::wire::WireText)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_BuildOutputImporter{identity: std::rc::Rc::new(()), f_file, f_specifier})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_file(&self)->crate::wire::WireText{self.0.borrow().f_file.clone()}
    pub fn f_specifier(&self)->crate::wire::WireText{self.0.borrow().f_specifier.clone()}
}
pub struct F_BuildOutputImporter {
    f_file: crate::wire::WireText,
    f_specifier: crate::wire::WireText,
}
impl F_BuildOutputImporter {
    pub fn new(f_file: crate::wire::WireText, f_specifier: crate::wire::WireText)->Self{Self{f_file, f_specifier}}
    pub fn f_file(&self)->&crate::wire::WireText{&self.f_file}
    pub fn f_specifier(&self)->&crate::wire::WireText{&self.f_specifier}
}

struct D_UnresolvedWorkspaceImport {
    identity: std::rc::Rc<()>,
    f_file: crate::wire::WireText,
    f_specifier: crate::wire::WireText,
    f_source: super::MaybeUndefined<crate::wire::WireText>,
}
#[derive(Clone)] pub struct T_UnresolvedWorkspaceImport(std::rc::Rc<std::cell::RefCell<D_UnresolvedWorkspaceImport>>);
impl T_UnresolvedWorkspaceImport {
    pub fn new(f_file: crate::wire::WireText, f_specifier: crate::wire::WireText, f_source: super::MaybeUndefined<crate::wire::WireText>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_UnresolvedWorkspaceImport{identity: std::rc::Rc::new(()), f_file, f_specifier, f_source})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_file(&self)->crate::wire::WireText{self.0.borrow().f_file.clone()}
    pub fn f_specifier(&self)->crate::wire::WireText{self.0.borrow().f_specifier.clone()}
    pub fn f_source(&self)->super::MaybeUndefined<crate::wire::WireText>{self.0.borrow().f_source.clone()}
}
pub struct F_UnresolvedWorkspaceImport {
    f_file: crate::wire::WireText,
    f_specifier: crate::wire::WireText,
    f_source: super::MaybeUndefined<crate::wire::WireText>,
}
impl F_UnresolvedWorkspaceImport {
    pub fn new(f_file: crate::wire::WireText, f_specifier: crate::wire::WireText, f_source: super::MaybeUndefined<crate::wire::WireText>)->Self{Self{f_file, f_specifier, f_source}}
    pub fn f_file(&self)->&crate::wire::WireText{&self.f_file}
    pub fn f_specifier(&self)->&crate::wire::WireText{&self.f_specifier}
    pub fn f_source(&self)->&super::MaybeUndefined<crate::wire::WireText>{&self.f_source}
}


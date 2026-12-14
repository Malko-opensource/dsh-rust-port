#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_WorkspaceEmitResult {
    identity: std::rc::Rc<()>,
    f_package: crate::wire::WireText,
    f_face: crate::contracts::port_model_b26d376d0d3d::T_TypertFace,
    f_exports: super::ReadonlyArray<crate::wire::WireText>,
    f_js: crate::wire::WireText,
    f_dts: crate::wire::WireText,
    f_remote: super::MaybeMissing<crate::public_types::port_emitter_d3fa3693e216::T_RemoteModelEmitResult>,
    f_packageRoot: crate::wire::WireText,
}
#[derive(Clone)] pub struct T_WorkspaceEmitResult(std::rc::Rc<std::cell::RefCell<D_WorkspaceEmitResult>>);
impl T_WorkspaceEmitResult {
    pub fn new(f_package: crate::wire::WireText, f_face: crate::contracts::port_model_b26d376d0d3d::T_TypertFace, f_exports: super::ReadonlyArray<crate::wire::WireText>, f_js: crate::wire::WireText, f_dts: crate::wire::WireText, f_remote: super::MaybeMissing<crate::public_types::port_emitter_d3fa3693e216::T_RemoteModelEmitResult>, f_packageRoot: crate::wire::WireText)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_WorkspaceEmitResult{identity: std::rc::Rc::new(()), f_package, f_face, f_exports, f_js, f_dts, f_remote, f_packageRoot})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_package(&self)->crate::wire::WireText{self.0.borrow().f_package.clone()}
    pub fn f_face(&self)->crate::contracts::port_model_b26d376d0d3d::T_TypertFace{self.0.borrow().f_face.clone()}
    pub fn f_exports(&self)->super::ReadonlyArray<crate::wire::WireText>{self.0.borrow().f_exports.clone()}
    pub fn f_js(&self)->crate::wire::WireText{self.0.borrow().f_js.clone()}
    pub fn f_dts(&self)->crate::wire::WireText{self.0.borrow().f_dts.clone()}
    pub fn f_remote(&self)->super::MaybeMissing<crate::public_types::port_emitter_d3fa3693e216::T_RemoteModelEmitResult>{self.0.borrow().f_remote.clone()}
    pub fn f_packageRoot(&self)->crate::wire::WireText{self.0.borrow().f_packageRoot.clone()}
}
pub struct F_WorkspaceEmitResult {
    f_package: crate::wire::WireText,
    f_face: crate::contracts::port_model_b26d376d0d3d::T_TypertFace,
    f_exports: super::FrozenArray<crate::wire::WireText>,
    f_js: crate::wire::WireText,
    f_dts: crate::wire::WireText,
    f_remote: super::MaybeMissing<super::Snapshot<crate::public_types::port_emitter_d3fa3693e216::F_RemoteModelEmitResult>>,
    f_packageRoot: crate::wire::WireText,
}
impl F_WorkspaceEmitResult {
    pub fn new(f_package: crate::wire::WireText, f_face: crate::contracts::port_model_b26d376d0d3d::T_TypertFace, f_exports: super::FrozenArray<crate::wire::WireText>, f_js: crate::wire::WireText, f_dts: crate::wire::WireText, f_remote: super::MaybeMissing<super::Snapshot<crate::public_types::port_emitter_d3fa3693e216::F_RemoteModelEmitResult>>, f_packageRoot: crate::wire::WireText)->Self{Self{f_package, f_face, f_exports, f_js, f_dts, f_remote, f_packageRoot}}
    pub fn f_package(&self)->&crate::wire::WireText{&self.f_package}
    pub fn f_face(&self)->&crate::contracts::port_model_b26d376d0d3d::T_TypertFace{&self.f_face}
    pub fn f_exports(&self)->&super::FrozenArray<crate::wire::WireText>{&self.f_exports}
    pub fn f_js(&self)->&crate::wire::WireText{&self.f_js}
    pub fn f_dts(&self)->&crate::wire::WireText{&self.f_dts}
    pub fn f_remote(&self)->&super::MaybeMissing<super::Snapshot<crate::public_types::port_emitter_d3fa3693e216::F_RemoteModelEmitResult>>{&self.f_remote}
    pub fn f_packageRoot(&self)->&crate::wire::WireText{&self.f_packageRoot}
}


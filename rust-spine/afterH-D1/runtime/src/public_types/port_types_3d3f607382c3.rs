#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_PluginDetails {
    identity: std::rc::Rc<()>,
    f_name: crate::wire::WireText,
}
#[derive(Clone)] pub struct T_PluginDetails(std::rc::Rc<std::cell::RefCell<D_PluginDetails>>);
impl T_PluginDetails {
    pub fn new(f_name: crate::wire::WireText)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_PluginDetails{identity: std::rc::Rc::new(()), f_name})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_name(&self)->crate::wire::WireText{self.0.borrow().f_name.clone()}
}
pub struct F_PluginDetails {
    f_name: crate::wire::WireText,
}
impl F_PluginDetails {
    pub fn new(f_name: crate::wire::WireText)->Self{Self{f_name}}
    pub fn f_name(&self)->&crate::wire::WireText{&self.f_name}
}

struct D_PluginData {
    identity: std::rc::Rc<()>,
    f_application: super::MaybeMissing<super::MaybeUndefined<crate::public_types::S_bf1750753e72bbadfd15a60f1c8f4fdef126872028fa20a8ac019b603fc63851>>,
    f_errorCode: super::MaybeMissing<super::MaybeUndefined<crate::public_types::S_6a316dafbde30a6cf7fd0290f5adf135b0a1e7be084ed906067e160e91509eb6>>,
    f_pendingBuilds: super::MaybeMissing<super::MaybeUndefined<super::NativeArray<crate::wire::WireText>>>,
}
#[derive(Clone)] pub struct T_PluginData(std::rc::Rc<std::cell::RefCell<D_PluginData>>);
impl T_PluginData {
    pub fn new(f_application: super::MaybeMissing<super::MaybeUndefined<crate::public_types::S_bf1750753e72bbadfd15a60f1c8f4fdef126872028fa20a8ac019b603fc63851>>, f_errorCode: super::MaybeMissing<super::MaybeUndefined<crate::public_types::S_6a316dafbde30a6cf7fd0290f5adf135b0a1e7be084ed906067e160e91509eb6>>, f_pendingBuilds: super::MaybeMissing<super::MaybeUndefined<super::NativeArray<crate::wire::WireText>>>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_PluginData{identity: std::rc::Rc::new(()), f_application, f_errorCode, f_pendingBuilds})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_application(&self)->super::MaybeMissing<super::MaybeUndefined<crate::public_types::S_bf1750753e72bbadfd15a60f1c8f4fdef126872028fa20a8ac019b603fc63851>>{self.0.borrow().f_application.clone()}
    pub fn f_errorCode(&self)->super::MaybeMissing<super::MaybeUndefined<crate::public_types::S_6a316dafbde30a6cf7fd0290f5adf135b0a1e7be084ed906067e160e91509eb6>>{self.0.borrow().f_errorCode.clone()}
    pub fn f_pendingBuilds(&self)->super::MaybeMissing<super::MaybeUndefined<super::NativeArray<crate::wire::WireText>>>{self.0.borrow().f_pendingBuilds.clone()}
}
pub struct F_PluginData {
    f_application: super::MaybeMissing<super::MaybeUndefined<crate::public_types::S_bf1750753e72bbadfd15a60f1c8f4fdef126872028fa20a8ac019b603fc63851>>,
    f_errorCode: super::MaybeMissing<super::MaybeUndefined<crate::public_types::S_6a316dafbde30a6cf7fd0290f5adf135b0a1e7be084ed906067e160e91509eb6>>,
    f_pendingBuilds: super::MaybeMissing<super::MaybeUndefined<super::FrozenArray<crate::wire::WireText>>>,
}
impl F_PluginData {
    pub fn new(f_application: super::MaybeMissing<super::MaybeUndefined<crate::public_types::S_bf1750753e72bbadfd15a60f1c8f4fdef126872028fa20a8ac019b603fc63851>>, f_errorCode: super::MaybeMissing<super::MaybeUndefined<crate::public_types::S_6a316dafbde30a6cf7fd0290f5adf135b0a1e7be084ed906067e160e91509eb6>>, f_pendingBuilds: super::MaybeMissing<super::MaybeUndefined<super::FrozenArray<crate::wire::WireText>>>)->Self{Self{f_application, f_errorCode, f_pendingBuilds}}
    pub fn f_application(&self)->&super::MaybeMissing<super::MaybeUndefined<crate::public_types::S_bf1750753e72bbadfd15a60f1c8f4fdef126872028fa20a8ac019b603fc63851>>{&self.f_application}
    pub fn f_errorCode(&self)->&super::MaybeMissing<super::MaybeUndefined<crate::public_types::S_6a316dafbde30a6cf7fd0290f5adf135b0a1e7be084ed906067e160e91509eb6>>{&self.f_errorCode}
    pub fn f_pendingBuilds(&self)->&super::MaybeMissing<super::MaybeUndefined<super::FrozenArray<crate::wire::WireText>>>{&self.f_pendingBuilds}
}

struct B_N_RecommendationDetails_1 {
    identity: std::rc::Rc<()>,
    f_status: crate::public_types::S_c12b1f9c33ad9b9accab52fa75f855cad39cd5251971d4bf7b776cd19bb1b200,
    f_title: crate::public_types::port_types_7f323fe93dec::T_LocalizedText,
    f_description: crate::public_types::port_types_7f323fe93dec::T_LocalizedText,
    f_enabled: bool,
    f_connector: super::MaybeMissing<crate::wire::LiteralBool<true>>,
}
#[derive(Clone)] pub struct N_RecommendationDetails_1(std::rc::Rc<std::cell::RefCell<B_N_RecommendationDetails_1>>);
impl N_RecommendationDetails_1 {
    pub fn new(f_status: crate::public_types::S_c12b1f9c33ad9b9accab52fa75f855cad39cd5251971d4bf7b776cd19bb1b200, f_title: crate::public_types::port_types_7f323fe93dec::T_LocalizedText, f_description: crate::public_types::port_types_7f323fe93dec::T_LocalizedText, f_enabled: bool, f_connector: super::MaybeMissing<crate::wire::LiteralBool<true>>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_RecommendationDetails_1{identity: std::rc::Rc::new(()), f_status, f_title, f_description, f_enabled, f_connector})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_status(&self)->crate::public_types::S_c12b1f9c33ad9b9accab52fa75f855cad39cd5251971d4bf7b776cd19bb1b200{self.0.borrow().f_status.clone()}
    pub fn f_title(&self)->crate::public_types::port_types_7f323fe93dec::T_LocalizedText{self.0.borrow().f_title.clone()}
    pub fn f_description(&self)->crate::public_types::port_types_7f323fe93dec::T_LocalizedText{self.0.borrow().f_description.clone()}
    pub fn f_enabled(&self)->bool{self.0.borrow().f_enabled.clone()}
    pub fn f_connector(&self)->super::MaybeMissing<crate::wire::LiteralBool<true>>{self.0.borrow().f_connector.clone()}
}

struct B_N_RecommendationDetails_2 {
    identity: std::rc::Rc<()>,
    f_status: crate::public_types::S_a91f201a93f492d9ffa739e9e7c02a6e6d28e0cd6afacfdb1274b82f01b822ee,
    f_title: crate::public_types::port_types_7f323fe93dec::T_LocalizedText,
    f_description: crate::public_types::port_types_7f323fe93dec::T_LocalizedText,
}
#[derive(Clone)] pub struct N_RecommendationDetails_2(std::rc::Rc<std::cell::RefCell<B_N_RecommendationDetails_2>>);
impl N_RecommendationDetails_2 {
    pub fn new(f_status: crate::public_types::S_a91f201a93f492d9ffa739e9e7c02a6e6d28e0cd6afacfdb1274b82f01b822ee, f_title: crate::public_types::port_types_7f323fe93dec::T_LocalizedText, f_description: crate::public_types::port_types_7f323fe93dec::T_LocalizedText)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_RecommendationDetails_2{identity: std::rc::Rc::new(()), f_status, f_title, f_description})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_status(&self)->crate::public_types::S_a91f201a93f492d9ffa739e9e7c02a6e6d28e0cd6afacfdb1274b82f01b822ee{self.0.borrow().f_status.clone()}
    pub fn f_title(&self)->crate::public_types::port_types_7f323fe93dec::T_LocalizedText{self.0.borrow().f_title.clone()}
    pub fn f_description(&self)->crate::public_types::port_types_7f323fe93dec::T_LocalizedText{self.0.borrow().f_description.clone()}
}

struct B_N_RecommendationDetails_3 {
    identity: std::rc::Rc<()>,
    f_status: crate::public_types::S_7d6913c66ff478bf7c934c26bddd17b72415f32bedb598c634631839c30314ac,
    f_reason: crate::public_types::S_22f314aa77184bd6a8fb87ba95f23c997e394aa48b9ce5045ccb3bd8411e57db,
}
#[derive(Clone)] pub struct N_RecommendationDetails_3(std::rc::Rc<std::cell::RefCell<B_N_RecommendationDetails_3>>);
impl N_RecommendationDetails_3 {
    pub fn new(f_status: crate::public_types::S_7d6913c66ff478bf7c934c26bddd17b72415f32bedb598c634631839c30314ac, f_reason: crate::public_types::S_22f314aa77184bd6a8fb87ba95f23c997e394aa48b9ce5045ccb3bd8411e57db)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_RecommendationDetails_3{identity: std::rc::Rc::new(()), f_status, f_reason})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_status(&self)->crate::public_types::S_7d6913c66ff478bf7c934c26bddd17b72415f32bedb598c634631839c30314ac{self.0.borrow().f_status.clone()}
    pub fn f_reason(&self)->crate::public_types::S_22f314aa77184bd6a8fb87ba95f23c997e394aa48b9ce5045ccb3bd8411e57db{self.0.borrow().f_reason.clone()}
}
pub struct Z_N_RecommendationDetails_3 {
    f_status: crate::public_types::S_7d6913c66ff478bf7c934c26bddd17b72415f32bedb598c634631839c30314ac,
    f_reason: crate::public_types::S_22f314aa77184bd6a8fb87ba95f23c997e394aa48b9ce5045ccb3bd8411e57db,
}
impl Z_N_RecommendationDetails_3 {
    pub fn new(f_status: crate::public_types::S_7d6913c66ff478bf7c934c26bddd17b72415f32bedb598c634631839c30314ac, f_reason: crate::public_types::S_22f314aa77184bd6a8fb87ba95f23c997e394aa48b9ce5045ccb3bd8411e57db)->Self{Self{f_status, f_reason}}
    pub fn f_status(&self)->&crate::public_types::S_7d6913c66ff478bf7c934c26bddd17b72415f32bedb598c634631839c30314ac{&self.f_status}
    pub fn f_reason(&self)->&crate::public_types::S_22f314aa77184bd6a8fb87ba95f23c997e394aa48b9ce5045ccb3bd8411e57db{&self.f_reason}
}

#[derive(Clone)] pub enum U_RecommendationDetails_0 { V0(crate::public_types::port_types_3d3f607382c3::N_RecommendationDetails_1), V1(crate::public_types::port_types_3d3f607382c3::N_RecommendationDetails_2), V2(crate::public_types::port_types_3d3f607382c3::N_RecommendationDetails_3) }

pub type T_RecommendationDetails = crate::public_types::port_types_3d3f607382c3::U_RecommendationDetails_0;

pub use crate::contracts::port_types_3d3f607382c3::T_PluginPhase as T_PluginPhase;


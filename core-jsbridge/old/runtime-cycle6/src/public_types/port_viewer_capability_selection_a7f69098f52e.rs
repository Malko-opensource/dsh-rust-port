#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct B_N_ViewerPluginPolicySelection_1 {
    identity: std::rc::Rc<()>,
    f_ok: crate::wire::LiteralBool<true>,
    f_selection: super::MaybeUndefined<super::ReadonlyArray<crate::public_types::port_share_api_types_47986477e47d::T_ViewerPluginPolicy>>,
}
#[derive(Clone)] pub struct N_ViewerPluginPolicySelection_1(std::rc::Rc<std::cell::RefCell<B_N_ViewerPluginPolicySelection_1>>);
impl N_ViewerPluginPolicySelection_1 {
    pub fn new(f_ok: crate::wire::LiteralBool<true>, f_selection: super::MaybeUndefined<super::ReadonlyArray<crate::public_types::port_share_api_types_47986477e47d::T_ViewerPluginPolicy>>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_ViewerPluginPolicySelection_1{identity: std::rc::Rc::new(()), f_ok, f_selection})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_ok(&self)->crate::wire::LiteralBool<true>{self.0.borrow().f_ok.clone()}
    pub fn f_selection(&self)->super::MaybeUndefined<super::ReadonlyArray<crate::public_types::port_share_api_types_47986477e47d::T_ViewerPluginPolicy>>{self.0.borrow().f_selection.clone()}
}
pub struct Z_N_ViewerPluginPolicySelection_1 {
    f_ok: crate::wire::LiteralBool<true>,
    f_selection: super::MaybeUndefined<super::FrozenArray<super::Snapshot<crate::public_types::port_share_api_types_47986477e47d::F_ViewerPluginPolicy>>>,
}
impl Z_N_ViewerPluginPolicySelection_1 {
    pub fn new(f_ok: crate::wire::LiteralBool<true>, f_selection: super::MaybeUndefined<super::FrozenArray<super::Snapshot<crate::public_types::port_share_api_types_47986477e47d::F_ViewerPluginPolicy>>>)->Self{Self{f_ok, f_selection}}
    pub fn f_ok(&self)->&crate::wire::LiteralBool<true>{&self.f_ok}
    pub fn f_selection(&self)->&super::MaybeUndefined<super::FrozenArray<super::Snapshot<crate::public_types::port_share_api_types_47986477e47d::F_ViewerPluginPolicy>>>{&self.f_selection}
}

struct B_N_ViewerPluginPolicySelection_2 {
    identity: std::rc::Rc<()>,
    f_ok: crate::wire::LiteralBool<false>,
    f_refusal: crate::public_types::port_viewer_capability_selection_a7f69098f52e::T_ViewerPluginPolicyRefusal,
}
#[derive(Clone)] pub struct N_ViewerPluginPolicySelection_2(std::rc::Rc<std::cell::RefCell<B_N_ViewerPluginPolicySelection_2>>);
impl N_ViewerPluginPolicySelection_2 {
    pub fn new(f_ok: crate::wire::LiteralBool<false>, f_refusal: crate::public_types::port_viewer_capability_selection_a7f69098f52e::T_ViewerPluginPolicyRefusal)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_ViewerPluginPolicySelection_2{identity: std::rc::Rc::new(()), f_ok, f_refusal})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_ok(&self)->crate::wire::LiteralBool<false>{self.0.borrow().f_ok.clone()}
    pub fn f_refusal(&self)->crate::public_types::port_viewer_capability_selection_a7f69098f52e::T_ViewerPluginPolicyRefusal{self.0.borrow().f_refusal.clone()}
}
pub struct Z_N_ViewerPluginPolicySelection_2 {
    f_ok: crate::wire::LiteralBool<false>,
    f_refusal: crate::public_types::port_viewer_capability_selection_a7f69098f52e::R_U_ViewerPluginPolicyRefusal_0,
}
impl Z_N_ViewerPluginPolicySelection_2 {
    pub fn new(f_ok: crate::wire::LiteralBool<false>, f_refusal: crate::public_types::port_viewer_capability_selection_a7f69098f52e::R_U_ViewerPluginPolicyRefusal_0)->Self{Self{f_ok, f_refusal}}
    pub fn f_ok(&self)->&crate::wire::LiteralBool<false>{&self.f_ok}
    pub fn f_refusal(&self)->&crate::public_types::port_viewer_capability_selection_a7f69098f52e::R_U_ViewerPluginPolicyRefusal_0{&self.f_refusal}
}

#[derive(Clone)] pub enum U_ViewerPluginPolicySelection_0 { V0(crate::public_types::port_viewer_capability_selection_a7f69098f52e::N_ViewerPluginPolicySelection_1), V1(crate::public_types::port_viewer_capability_selection_a7f69098f52e::N_ViewerPluginPolicySelection_2) }

pub enum R_U_ViewerPluginPolicySelection_0 { V0(super::Snapshot<crate::public_types::port_viewer_capability_selection_a7f69098f52e::Z_N_ViewerPluginPolicySelection_1>), V1(super::Snapshot<crate::public_types::port_viewer_capability_selection_a7f69098f52e::Z_N_ViewerPluginPolicySelection_2>) }

pub type T_ViewerPluginPolicySelection = crate::public_types::port_viewer_capability_selection_a7f69098f52e::U_ViewerPluginPolicySelection_0;

struct B_N_ViewerPluginPolicyRefusal_1 {
    identity: std::rc::Rc<()>,
    f_code: crate::public_types::S_890e72f7822f93dca99f0176cadc0976ca48bb1c0f7fe539e05941f8eacfb7bb,
}
#[derive(Clone)] pub struct N_ViewerPluginPolicyRefusal_1(std::rc::Rc<std::cell::RefCell<B_N_ViewerPluginPolicyRefusal_1>>);
impl N_ViewerPluginPolicyRefusal_1 {
    pub fn new(f_code: crate::public_types::S_890e72f7822f93dca99f0176cadc0976ca48bb1c0f7fe539e05941f8eacfb7bb)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_ViewerPluginPolicyRefusal_1{identity: std::rc::Rc::new(()), f_code})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_code(&self)->crate::public_types::S_890e72f7822f93dca99f0176cadc0976ca48bb1c0f7fe539e05941f8eacfb7bb{self.0.borrow().f_code.clone()}
}
pub struct Z_N_ViewerPluginPolicyRefusal_1 {
    f_code: crate::public_types::S_890e72f7822f93dca99f0176cadc0976ca48bb1c0f7fe539e05941f8eacfb7bb,
}
impl Z_N_ViewerPluginPolicyRefusal_1 {
    pub fn new(f_code: crate::public_types::S_890e72f7822f93dca99f0176cadc0976ca48bb1c0f7fe539e05941f8eacfb7bb)->Self{Self{f_code}}
    pub fn f_code(&self)->&crate::public_types::S_890e72f7822f93dca99f0176cadc0976ca48bb1c0f7fe539e05941f8eacfb7bb{&self.f_code}
}

struct B_N_ViewerPluginPolicyRefusal_2 {
    identity: std::rc::Rc<()>,
    f_code: crate::public_types::S_3a130b6ff9d6bb786470d822676beeffc47da192a3753f50f8b9304ee90e2ebf,
    f_plugin: crate::wire::WireText,
}
#[derive(Clone)] pub struct N_ViewerPluginPolicyRefusal_2(std::rc::Rc<std::cell::RefCell<B_N_ViewerPluginPolicyRefusal_2>>);
impl N_ViewerPluginPolicyRefusal_2 {
    pub fn new(f_code: crate::public_types::S_3a130b6ff9d6bb786470d822676beeffc47da192a3753f50f8b9304ee90e2ebf, f_plugin: crate::wire::WireText)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_ViewerPluginPolicyRefusal_2{identity: std::rc::Rc::new(()), f_code, f_plugin})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_code(&self)->crate::public_types::S_3a130b6ff9d6bb786470d822676beeffc47da192a3753f50f8b9304ee90e2ebf{self.0.borrow().f_code.clone()}
    pub fn f_plugin(&self)->crate::wire::WireText{self.0.borrow().f_plugin.clone()}
}
pub struct Z_N_ViewerPluginPolicyRefusal_2 {
    f_code: crate::public_types::S_3a130b6ff9d6bb786470d822676beeffc47da192a3753f50f8b9304ee90e2ebf,
    f_plugin: crate::wire::WireText,
}
impl Z_N_ViewerPluginPolicyRefusal_2 {
    pub fn new(f_code: crate::public_types::S_3a130b6ff9d6bb786470d822676beeffc47da192a3753f50f8b9304ee90e2ebf, f_plugin: crate::wire::WireText)->Self{Self{f_code, f_plugin}}
    pub fn f_code(&self)->&crate::public_types::S_3a130b6ff9d6bb786470d822676beeffc47da192a3753f50f8b9304ee90e2ebf{&self.f_code}
    pub fn f_plugin(&self)->&crate::wire::WireText{&self.f_plugin}
}

struct B_N_ViewerPluginPolicyRefusal_3 {
    identity: std::rc::Rc<()>,
    f_code: crate::public_types::S_d475874e3266966d598f0769b52f4449f9614cff7886639ef175a088baf03f03,
    f_plugin: crate::wire::WireText,
    f_endpoint: crate::wire::WireText,
}
#[derive(Clone)] pub struct N_ViewerPluginPolicyRefusal_3(std::rc::Rc<std::cell::RefCell<B_N_ViewerPluginPolicyRefusal_3>>);
impl N_ViewerPluginPolicyRefusal_3 {
    pub fn new(f_code: crate::public_types::S_d475874e3266966d598f0769b52f4449f9614cff7886639ef175a088baf03f03, f_plugin: crate::wire::WireText, f_endpoint: crate::wire::WireText)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_ViewerPluginPolicyRefusal_3{identity: std::rc::Rc::new(()), f_code, f_plugin, f_endpoint})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_code(&self)->crate::public_types::S_d475874e3266966d598f0769b52f4449f9614cff7886639ef175a088baf03f03{self.0.borrow().f_code.clone()}
    pub fn f_plugin(&self)->crate::wire::WireText{self.0.borrow().f_plugin.clone()}
    pub fn f_endpoint(&self)->crate::wire::WireText{self.0.borrow().f_endpoint.clone()}
}
pub struct Z_N_ViewerPluginPolicyRefusal_3 {
    f_code: crate::public_types::S_d475874e3266966d598f0769b52f4449f9614cff7886639ef175a088baf03f03,
    f_plugin: crate::wire::WireText,
    f_endpoint: crate::wire::WireText,
}
impl Z_N_ViewerPluginPolicyRefusal_3 {
    pub fn new(f_code: crate::public_types::S_d475874e3266966d598f0769b52f4449f9614cff7886639ef175a088baf03f03, f_plugin: crate::wire::WireText, f_endpoint: crate::wire::WireText)->Self{Self{f_code, f_plugin, f_endpoint}}
    pub fn f_code(&self)->&crate::public_types::S_d475874e3266966d598f0769b52f4449f9614cff7886639ef175a088baf03f03{&self.f_code}
    pub fn f_plugin(&self)->&crate::wire::WireText{&self.f_plugin}
    pub fn f_endpoint(&self)->&crate::wire::WireText{&self.f_endpoint}
}

#[derive(Clone)] pub enum U_ViewerPluginPolicyRefusal_0 { V0(crate::public_types::port_viewer_capability_selection_a7f69098f52e::N_ViewerPluginPolicyRefusal_1), V1(crate::public_types::port_viewer_capability_selection_a7f69098f52e::N_ViewerPluginPolicyRefusal_2), V2(crate::public_types::port_viewer_capability_selection_a7f69098f52e::N_ViewerPluginPolicyRefusal_3) }

pub enum R_U_ViewerPluginPolicyRefusal_0 { V0(super::Snapshot<crate::public_types::port_viewer_capability_selection_a7f69098f52e::Z_N_ViewerPluginPolicyRefusal_1>), V1(super::Snapshot<crate::public_types::port_viewer_capability_selection_a7f69098f52e::Z_N_ViewerPluginPolicyRefusal_2>), V2(super::Snapshot<crate::public_types::port_viewer_capability_selection_a7f69098f52e::Z_N_ViewerPluginPolicyRefusal_3>) }

pub type T_ViewerPluginPolicyRefusal = crate::public_types::port_viewer_capability_selection_a7f69098f52e::U_ViewerPluginPolicyRefusal_0;


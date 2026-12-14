#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct B_N_JobView_0 {
    identity: std::rc::Rc<()>,
    f_total: f64,
    f_earliest: f64,
    f_spillPaths: super::MaybeMissing<super::ReadonlyArray<crate::wire::WireText>>,
}
#[derive(Clone)] pub struct N_JobView_0(std::rc::Rc<std::cell::RefCell<B_N_JobView_0>>);
impl N_JobView_0 {
    pub fn new(f_total: f64, f_earliest: f64, f_spillPaths: super::MaybeMissing<super::ReadonlyArray<crate::wire::WireText>>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_JobView_0{identity: std::rc::Rc::new(()), f_total, f_earliest, f_spillPaths})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_total(&self)->f64{self.0.borrow().f_total.clone()}
    pub fn f_earliest(&self)->f64{self.0.borrow().f_earliest.clone()}
    pub fn f_spillPaths(&self)->super::MaybeMissing<super::ReadonlyArray<crate::wire::WireText>>{self.0.borrow().f_spillPaths.clone()}
}
pub struct Z_N_JobView_0 {
    f_total: f64,
    f_earliest: f64,
    f_spillPaths: super::MaybeMissing<super::FrozenArray<crate::wire::WireText>>,
}
impl Z_N_JobView_0 {
    pub fn new(f_total: f64, f_earliest: f64, f_spillPaths: super::MaybeMissing<super::FrozenArray<crate::wire::WireText>>)->Self{Self{f_total, f_earliest, f_spillPaths}}
    pub fn f_total(&self)->&f64{&self.f_total}
    pub fn f_earliest(&self)->&f64{&self.f_earliest}
    pub fn f_spillPaths(&self)->&super::MaybeMissing<super::FrozenArray<crate::wire::WireText>>{&self.f_spillPaths}
}

struct D_JobView {
    identity: std::rc::Rc<()>,
    f_id: crate::brands::port_brand_8ce26f8934a8::T_JobId,
    f_kind: crate::wire::WireText,
    f_label: crate::wire::WireText,
    f_owner: super::MaybeMissing<crate::brands::port_types_22a48cfd3f08::T_SessionId>,
    f_outputLimitBytes: super::MaybeMissing<f64>,
    f_status: crate::contracts::port_view_2419c3ad2d56::T_JobStatus,
    f_progress: super::MaybeMissing<crate::wire::WireText>,
    f_detail: super::MaybeMissing<crate::wire::WireText>,
    f_exitCode: super::MaybeMissing<f64>,
    f_startedAt: f64,
    f_finishedAt: super::MaybeMissing<f64>,
    f_output: crate::public_types::port_view_2419c3ad2d56::N_JobView_0,
}
#[derive(Clone)] pub struct T_JobView(std::rc::Rc<std::cell::RefCell<D_JobView>>);
impl T_JobView {
    pub fn new(f_id: crate::brands::port_brand_8ce26f8934a8::T_JobId, f_kind: crate::wire::WireText, f_label: crate::wire::WireText, f_owner: super::MaybeMissing<crate::brands::port_types_22a48cfd3f08::T_SessionId>, f_outputLimitBytes: super::MaybeMissing<f64>, f_status: crate::contracts::port_view_2419c3ad2d56::T_JobStatus, f_progress: super::MaybeMissing<crate::wire::WireText>, f_detail: super::MaybeMissing<crate::wire::WireText>, f_exitCode: super::MaybeMissing<f64>, f_startedAt: f64, f_finishedAt: super::MaybeMissing<f64>, f_output: crate::public_types::port_view_2419c3ad2d56::N_JobView_0)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_JobView{identity: std::rc::Rc::new(()), f_id, f_kind, f_label, f_owner, f_outputLimitBytes, f_status, f_progress, f_detail, f_exitCode, f_startedAt, f_finishedAt, f_output})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_id(&self)->crate::brands::port_brand_8ce26f8934a8::T_JobId{self.0.borrow().f_id.clone()}
    pub fn f_kind(&self)->crate::wire::WireText{self.0.borrow().f_kind.clone()}
    pub fn f_label(&self)->crate::wire::WireText{self.0.borrow().f_label.clone()}
    pub fn f_owner(&self)->super::MaybeMissing<crate::brands::port_types_22a48cfd3f08::T_SessionId>{self.0.borrow().f_owner.clone()}
    pub fn f_outputLimitBytes(&self)->super::MaybeMissing<f64>{self.0.borrow().f_outputLimitBytes.clone()}
    pub fn f_status(&self)->crate::contracts::port_view_2419c3ad2d56::T_JobStatus{self.0.borrow().f_status.clone()}
    pub fn f_progress(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_progress.clone()}
    pub fn f_detail(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_detail.clone()}
    pub fn f_exitCode(&self)->super::MaybeMissing<f64>{self.0.borrow().f_exitCode.clone()}
    pub fn f_startedAt(&self)->f64{self.0.borrow().f_startedAt.clone()}
    pub fn f_finishedAt(&self)->super::MaybeMissing<f64>{self.0.borrow().f_finishedAt.clone()}
    pub fn f_output(&self)->crate::public_types::port_view_2419c3ad2d56::N_JobView_0{self.0.borrow().f_output.clone()}
}
pub struct F_JobView {
    f_id: crate::brands::port_brand_8ce26f8934a8::T_JobId,
    f_kind: crate::wire::WireText,
    f_label: crate::wire::WireText,
    f_owner: super::MaybeMissing<crate::brands::port_types_22a48cfd3f08::T_SessionId>,
    f_outputLimitBytes: super::MaybeMissing<f64>,
    f_status: crate::contracts::port_view_2419c3ad2d56::T_JobStatus,
    f_progress: super::MaybeMissing<crate::wire::WireText>,
    f_detail: super::MaybeMissing<crate::wire::WireText>,
    f_exitCode: super::MaybeMissing<f64>,
    f_startedAt: f64,
    f_finishedAt: super::MaybeMissing<f64>,
    f_output: super::Snapshot<crate::public_types::port_view_2419c3ad2d56::Z_N_JobView_0>,
}
impl F_JobView {
    pub fn new(f_id: crate::brands::port_brand_8ce26f8934a8::T_JobId, f_kind: crate::wire::WireText, f_label: crate::wire::WireText, f_owner: super::MaybeMissing<crate::brands::port_types_22a48cfd3f08::T_SessionId>, f_outputLimitBytes: super::MaybeMissing<f64>, f_status: crate::contracts::port_view_2419c3ad2d56::T_JobStatus, f_progress: super::MaybeMissing<crate::wire::WireText>, f_detail: super::MaybeMissing<crate::wire::WireText>, f_exitCode: super::MaybeMissing<f64>, f_startedAt: f64, f_finishedAt: super::MaybeMissing<f64>, f_output: super::Snapshot<crate::public_types::port_view_2419c3ad2d56::Z_N_JobView_0>)->Self{Self{f_id, f_kind, f_label, f_owner, f_outputLimitBytes, f_status, f_progress, f_detail, f_exitCode, f_startedAt, f_finishedAt, f_output}}
    pub fn f_id(&self)->&crate::brands::port_brand_8ce26f8934a8::T_JobId{&self.f_id}
    pub fn f_kind(&self)->&crate::wire::WireText{&self.f_kind}
    pub fn f_label(&self)->&crate::wire::WireText{&self.f_label}
    pub fn f_owner(&self)->&super::MaybeMissing<crate::brands::port_types_22a48cfd3f08::T_SessionId>{&self.f_owner}
    pub fn f_outputLimitBytes(&self)->&super::MaybeMissing<f64>{&self.f_outputLimitBytes}
    pub fn f_status(&self)->&crate::contracts::port_view_2419c3ad2d56::T_JobStatus{&self.f_status}
    pub fn f_progress(&self)->&super::MaybeMissing<crate::wire::WireText>{&self.f_progress}
    pub fn f_detail(&self)->&super::MaybeMissing<crate::wire::WireText>{&self.f_detail}
    pub fn f_exitCode(&self)->&super::MaybeMissing<f64>{&self.f_exitCode}
    pub fn f_startedAt(&self)->&f64{&self.f_startedAt}
    pub fn f_finishedAt(&self)->&super::MaybeMissing<f64>{&self.f_finishedAt}
    pub fn f_output(&self)->&super::Snapshot<crate::public_types::port_view_2419c3ad2d56::Z_N_JobView_0>{&self.f_output}
}


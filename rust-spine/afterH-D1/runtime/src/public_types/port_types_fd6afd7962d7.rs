#![allow(non_snake_case,non_camel_case_types,dead_code)]

pub type T_JobEventListener = super::NativeCallable<super::Unknown, (crate::public_types::port_types_fd6afd7962d7::T_JobEvent,), Vec<super::Unknown>, super::IgnoredReturn>;

struct B_N_JobEvent_1 {
    identity: std::rc::Rc<()>,
    f_type: crate::public_types::S_00a94bbb378c55cfc08dc90750684663b979f7e0b7bce8158e91cdead820a190,
    f_job: crate::public_types::port_view_2419c3ad2d56::T_JobView,
}
#[derive(Clone)] pub struct N_JobEvent_1(std::rc::Rc<std::cell::RefCell<B_N_JobEvent_1>>);
impl N_JobEvent_1 {
    pub fn new(f_type: crate::public_types::S_00a94bbb378c55cfc08dc90750684663b979f7e0b7bce8158e91cdead820a190, f_job: crate::public_types::port_view_2419c3ad2d56::T_JobView)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_JobEvent_1{identity: std::rc::Rc::new(()), f_type, f_job})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_type(&self)->crate::public_types::S_00a94bbb378c55cfc08dc90750684663b979f7e0b7bce8158e91cdead820a190{self.0.borrow().f_type.clone()}
    pub fn f_job(&self)->crate::public_types::port_view_2419c3ad2d56::T_JobView{self.0.borrow().f_job.clone()}
}
pub struct Z_N_JobEvent_1 {
    f_type: crate::public_types::S_00a94bbb378c55cfc08dc90750684663b979f7e0b7bce8158e91cdead820a190,
    f_job: super::Snapshot<crate::public_types::port_view_2419c3ad2d56::F_JobView>,
}
impl Z_N_JobEvent_1 {
    pub fn new(f_type: crate::public_types::S_00a94bbb378c55cfc08dc90750684663b979f7e0b7bce8158e91cdead820a190, f_job: super::Snapshot<crate::public_types::port_view_2419c3ad2d56::F_JobView>)->Self{Self{f_type, f_job}}
    pub fn f_type(&self)->&crate::public_types::S_00a94bbb378c55cfc08dc90750684663b979f7e0b7bce8158e91cdead820a190{&self.f_type}
    pub fn f_job(&self)->&super::Snapshot<crate::public_types::port_view_2419c3ad2d56::F_JobView>{&self.f_job}
}

struct B_N_JobEvent_2 {
    identity: std::rc::Rc<()>,
    f_type: crate::public_types::S_36b135492f2a3090c5327a80340db5af63e0a4133e722a06eda51f20287075e9,
    f_job: crate::public_types::port_view_2419c3ad2d56::T_JobView,
    f_cause: crate::contracts::port_types_fd6afd7962d7::T_JobSettleCause,
    f_awaited: bool,
}
#[derive(Clone)] pub struct N_JobEvent_2(std::rc::Rc<std::cell::RefCell<B_N_JobEvent_2>>);
impl N_JobEvent_2 {
    pub fn new(f_type: crate::public_types::S_36b135492f2a3090c5327a80340db5af63e0a4133e722a06eda51f20287075e9, f_job: crate::public_types::port_view_2419c3ad2d56::T_JobView, f_cause: crate::contracts::port_types_fd6afd7962d7::T_JobSettleCause, f_awaited: bool)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_JobEvent_2{identity: std::rc::Rc::new(()), f_type, f_job, f_cause, f_awaited})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_type(&self)->crate::public_types::S_36b135492f2a3090c5327a80340db5af63e0a4133e722a06eda51f20287075e9{self.0.borrow().f_type.clone()}
    pub fn f_job(&self)->crate::public_types::port_view_2419c3ad2d56::T_JobView{self.0.borrow().f_job.clone()}
    pub fn f_cause(&self)->crate::contracts::port_types_fd6afd7962d7::T_JobSettleCause{self.0.borrow().f_cause.clone()}
    pub fn f_awaited(&self)->bool{self.0.borrow().f_awaited.clone()}
}
pub struct Z_N_JobEvent_2 {
    f_type: crate::public_types::S_36b135492f2a3090c5327a80340db5af63e0a4133e722a06eda51f20287075e9,
    f_job: super::Snapshot<crate::public_types::port_view_2419c3ad2d56::F_JobView>,
    f_cause: crate::contracts::port_types_fd6afd7962d7::T_JobSettleCause,
    f_awaited: bool,
}
impl Z_N_JobEvent_2 {
    pub fn new(f_type: crate::public_types::S_36b135492f2a3090c5327a80340db5af63e0a4133e722a06eda51f20287075e9, f_job: super::Snapshot<crate::public_types::port_view_2419c3ad2d56::F_JobView>, f_cause: crate::contracts::port_types_fd6afd7962d7::T_JobSettleCause, f_awaited: bool)->Self{Self{f_type, f_job, f_cause, f_awaited}}
    pub fn f_type(&self)->&crate::public_types::S_36b135492f2a3090c5327a80340db5af63e0a4133e722a06eda51f20287075e9{&self.f_type}
    pub fn f_job(&self)->&super::Snapshot<crate::public_types::port_view_2419c3ad2d56::F_JobView>{&self.f_job}
    pub fn f_cause(&self)->&crate::contracts::port_types_fd6afd7962d7::T_JobSettleCause{&self.f_cause}
    pub fn f_awaited(&self)->&bool{&self.f_awaited}
}

struct B_N_JobEvent_3 {
    identity: std::rc::Rc<()>,
    f_type: crate::public_types::S_dcf8d25e4236f77e4c15c0b03c51c61e25b327be06e400eaf5dd60664ca3f1aa,
    f_id: crate::brands::port_brand_8ce26f8934a8::T_JobId,
    f_owner: super::MaybeMissing<crate::brands::port_types_22a48cfd3f08::T_SessionId>,
    f_total: f64,
}
#[derive(Clone)] pub struct N_JobEvent_3(std::rc::Rc<std::cell::RefCell<B_N_JobEvent_3>>);
impl N_JobEvent_3 {
    pub fn new(f_type: crate::public_types::S_dcf8d25e4236f77e4c15c0b03c51c61e25b327be06e400eaf5dd60664ca3f1aa, f_id: crate::brands::port_brand_8ce26f8934a8::T_JobId, f_owner: super::MaybeMissing<crate::brands::port_types_22a48cfd3f08::T_SessionId>, f_total: f64)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_JobEvent_3{identity: std::rc::Rc::new(()), f_type, f_id, f_owner, f_total})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_type(&self)->crate::public_types::S_dcf8d25e4236f77e4c15c0b03c51c61e25b327be06e400eaf5dd60664ca3f1aa{self.0.borrow().f_type.clone()}
    pub fn f_id(&self)->crate::brands::port_brand_8ce26f8934a8::T_JobId{self.0.borrow().f_id.clone()}
    pub fn f_owner(&self)->super::MaybeMissing<crate::brands::port_types_22a48cfd3f08::T_SessionId>{self.0.borrow().f_owner.clone()}
    pub fn f_total(&self)->f64{self.0.borrow().f_total.clone()}
}
pub struct Z_N_JobEvent_3 {
    f_type: crate::public_types::S_dcf8d25e4236f77e4c15c0b03c51c61e25b327be06e400eaf5dd60664ca3f1aa,
    f_id: crate::brands::port_brand_8ce26f8934a8::T_JobId,
    f_owner: super::MaybeMissing<crate::brands::port_types_22a48cfd3f08::T_SessionId>,
    f_total: f64,
}
impl Z_N_JobEvent_3 {
    pub fn new(f_type: crate::public_types::S_dcf8d25e4236f77e4c15c0b03c51c61e25b327be06e400eaf5dd60664ca3f1aa, f_id: crate::brands::port_brand_8ce26f8934a8::T_JobId, f_owner: super::MaybeMissing<crate::brands::port_types_22a48cfd3f08::T_SessionId>, f_total: f64)->Self{Self{f_type, f_id, f_owner, f_total}}
    pub fn f_type(&self)->&crate::public_types::S_dcf8d25e4236f77e4c15c0b03c51c61e25b327be06e400eaf5dd60664ca3f1aa{&self.f_type}
    pub fn f_id(&self)->&crate::brands::port_brand_8ce26f8934a8::T_JobId{&self.f_id}
    pub fn f_owner(&self)->&super::MaybeMissing<crate::brands::port_types_22a48cfd3f08::T_SessionId>{&self.f_owner}
    pub fn f_total(&self)->&f64{&self.f_total}
}

#[derive(Clone)] pub enum U_JobEvent_0 { V0(crate::public_types::port_types_fd6afd7962d7::N_JobEvent_1), V1(crate::public_types::port_types_fd6afd7962d7::N_JobEvent_2), V2(crate::public_types::port_types_fd6afd7962d7::N_JobEvent_3) }

pub enum R_U_JobEvent_0 { V0(super::Snapshot<crate::public_types::port_types_fd6afd7962d7::Z_N_JobEvent_1>), V1(super::Snapshot<crate::public_types::port_types_fd6afd7962d7::Z_N_JobEvent_2>), V2(super::Snapshot<crate::public_types::port_types_fd6afd7962d7::Z_N_JobEvent_3>) }

pub type T_JobEvent = crate::public_types::port_types_fd6afd7962d7::U_JobEvent_0;


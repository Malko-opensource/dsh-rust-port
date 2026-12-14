#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_SurfaceTokensFold {
    identity: std::rc::Rc<()>,
    f_deltaTokens: f64,
    f_claim: super::MaybeUndefined<crate::public_types::port_surface_projection_c1956a31acc6::T_ShadowPriceClaim>,
}
#[derive(Clone)] pub struct T_SurfaceTokensFold(std::rc::Rc<std::cell::RefCell<D_SurfaceTokensFold>>);
impl T_SurfaceTokensFold {
    pub fn new(f_deltaTokens: f64, f_claim: super::MaybeUndefined<crate::public_types::port_surface_projection_c1956a31acc6::T_ShadowPriceClaim>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_SurfaceTokensFold{identity: std::rc::Rc::new(()), f_deltaTokens, f_claim})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_deltaTokens(&self)->f64{self.0.borrow().f_deltaTokens.clone()}
    pub fn f_claim(&self)->super::MaybeUndefined<crate::public_types::port_surface_projection_c1956a31acc6::T_ShadowPriceClaim>{self.0.borrow().f_claim.clone()}
}
pub struct F_SurfaceTokensFold {
    f_deltaTokens: f64,
    f_claim: super::MaybeUndefined<super::Snapshot<crate::public_types::port_surface_projection_c1956a31acc6::F_ShadowPriceClaim>>,
}
impl F_SurfaceTokensFold {
    pub fn new(f_deltaTokens: f64, f_claim: super::MaybeUndefined<super::Snapshot<crate::public_types::port_surface_projection_c1956a31acc6::F_ShadowPriceClaim>>)->Self{Self{f_deltaTokens, f_claim}}
    pub fn f_deltaTokens(&self)->&f64{&self.f_deltaTokens}
    pub fn f_claim(&self)->&super::MaybeUndefined<super::Snapshot<crate::public_types::port_surface_projection_c1956a31acc6::F_ShadowPriceClaim>>{&self.f_claim}
}

struct D_ShadowPriceClaim {
    identity: std::rc::Rc<()>,
    f_start: crate::brands::port_types_22a48cfd3f08::T_SessionSeq,
    f_end: crate::brands::port_types_22a48cfd3f08::T_SessionSeq,
    f_tokens: f64,
}
#[derive(Clone)] pub struct T_ShadowPriceClaim(std::rc::Rc<std::cell::RefCell<D_ShadowPriceClaim>>);
impl T_ShadowPriceClaim {
    pub fn new(f_start: crate::brands::port_types_22a48cfd3f08::T_SessionSeq, f_end: crate::brands::port_types_22a48cfd3f08::T_SessionSeq, f_tokens: f64)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_ShadowPriceClaim{identity: std::rc::Rc::new(()), f_start, f_end, f_tokens})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_start(&self)->crate::brands::port_types_22a48cfd3f08::T_SessionSeq{self.0.borrow().f_start.clone()}
    pub fn set_f_start(&self,value:crate::brands::port_types_22a48cfd3f08::T_SessionSeq){self.0.borrow_mut().f_start=value;}
    pub fn f_end(&self)->crate::brands::port_types_22a48cfd3f08::T_SessionSeq{self.0.borrow().f_end.clone()}
    pub fn set_f_end(&self,value:crate::brands::port_types_22a48cfd3f08::T_SessionSeq){self.0.borrow_mut().f_end=value;}
    pub fn f_tokens(&self)->f64{self.0.borrow().f_tokens.clone()}
    pub fn set_f_tokens(&self,value:f64){self.0.borrow_mut().f_tokens=value;}
}
pub struct F_ShadowPriceClaim {
    f_start: crate::brands::port_types_22a48cfd3f08::T_SessionSeq,
    f_end: crate::brands::port_types_22a48cfd3f08::T_SessionSeq,
    f_tokens: f64,
}
impl F_ShadowPriceClaim {
    pub fn new(f_start: crate::brands::port_types_22a48cfd3f08::T_SessionSeq, f_end: crate::brands::port_types_22a48cfd3f08::T_SessionSeq, f_tokens: f64)->Self{Self{f_start, f_end, f_tokens}}
    pub fn f_start(&self)->&crate::brands::port_types_22a48cfd3f08::T_SessionSeq{&self.f_start}
    pub fn f_end(&self)->&crate::brands::port_types_22a48cfd3f08::T_SessionSeq{&self.f_end}
    pub fn f_tokens(&self)->&f64{&self.f_tokens}
}


#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_PlanProjection {
    identity: std::rc::Rc<()>,
    f_active: bool,
    f_pending: bool,
}
#[derive(Clone)] pub struct T_PlanProjection(std::rc::Rc<std::cell::RefCell<D_PlanProjection>>);
impl T_PlanProjection {
    pub fn new(f_active: bool, f_pending: bool)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_PlanProjection{identity: std::rc::Rc::new(()), f_active, f_pending})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_active(&self)->bool{self.0.borrow().f_active.clone()}
    pub fn set_f_active(&self,value:bool){self.0.borrow_mut().f_active=value;}
    pub fn f_pending(&self)->bool{self.0.borrow().f_pending.clone()}
    pub fn set_f_pending(&self,value:bool){self.0.borrow_mut().f_pending=value;}
}
pub struct F_PlanProjection {
    f_active: bool,
    f_pending: bool,
}
impl F_PlanProjection {
    pub fn new(f_active: bool, f_pending: bool)->Self{Self{f_active, f_pending}}
    pub fn f_active(&self)->&bool{&self.f_active}
    pub fn f_pending(&self)->&bool{&self.f_pending}
}

struct B_N_PlanUnitState_0 {
    identity: std::rc::Rc<()>,
    f_commandId: crate::brands::port_brand_dd6afa013d00::T_CommandId,
    f_wanted: bool,
}
#[derive(Clone)] pub struct N_PlanUnitState_0(std::rc::Rc<std::cell::RefCell<B_N_PlanUnitState_0>>);
impl N_PlanUnitState_0 {
    pub fn new(f_commandId: crate::brands::port_brand_dd6afa013d00::T_CommandId, f_wanted: bool)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_PlanUnitState_0{identity: std::rc::Rc::new(()), f_commandId, f_wanted})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_commandId(&self)->crate::brands::port_brand_dd6afa013d00::T_CommandId{self.0.borrow().f_commandId.clone()}
    pub fn set_f_commandId(&self,value:crate::brands::port_brand_dd6afa013d00::T_CommandId){self.0.borrow_mut().f_commandId=value;}
    pub fn f_wanted(&self)->bool{self.0.borrow().f_wanted.clone()}
    pub fn set_f_wanted(&self,value:bool){self.0.borrow_mut().f_wanted=value;}
}
pub struct Z_N_PlanUnitState_0 {
    f_commandId: crate::brands::port_brand_dd6afa013d00::T_CommandId,
    f_wanted: bool,
}
impl Z_N_PlanUnitState_0 {
    pub fn new(f_commandId: crate::brands::port_brand_dd6afa013d00::T_CommandId, f_wanted: bool)->Self{Self{f_commandId, f_wanted}}
    pub fn f_commandId(&self)->&crate::brands::port_brand_dd6afa013d00::T_CommandId{&self.f_commandId}
    pub fn f_wanted(&self)->&bool{&self.f_wanted}
}

struct D_PlanUnitState {
    identity: std::rc::Rc<()>,
    f_active: bool,
    f_wanted: super::Nullable<bool>,
    f_running: super::Nullable<crate::public_types::port_types_3adb5b6692b1::N_PlanUnitState_0>,
    f_entered: bool,
}
#[derive(Clone)] pub struct T_PlanUnitState(std::rc::Rc<std::cell::RefCell<D_PlanUnitState>>);
impl T_PlanUnitState {
    pub fn new(f_active: bool, f_wanted: super::Nullable<bool>, f_running: super::Nullable<crate::public_types::port_types_3adb5b6692b1::N_PlanUnitState_0>, f_entered: bool)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_PlanUnitState{identity: std::rc::Rc::new(()), f_active, f_wanted, f_running, f_entered})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_active(&self)->bool{self.0.borrow().f_active.clone()}
    pub fn set_f_active(&self,value:bool){self.0.borrow_mut().f_active=value;}
    pub fn f_wanted(&self)->super::Nullable<bool>{self.0.borrow().f_wanted.clone()}
    pub fn set_f_wanted(&self,value:super::Nullable<bool>){self.0.borrow_mut().f_wanted=value;}
    pub fn f_running(&self)->super::Nullable<crate::public_types::port_types_3adb5b6692b1::N_PlanUnitState_0>{self.0.borrow().f_running.clone()}
    pub fn set_f_running(&self,value:super::Nullable<crate::public_types::port_types_3adb5b6692b1::N_PlanUnitState_0>){self.0.borrow_mut().f_running=value;}
    pub fn f_entered(&self)->bool{self.0.borrow().f_entered.clone()}
    pub fn set_f_entered(&self,value:bool){self.0.borrow_mut().f_entered=value;}
}
pub struct F_PlanUnitState {
    f_active: bool,
    f_wanted: super::Nullable<bool>,
    f_running: super::Nullable<super::Snapshot<crate::public_types::port_types_3adb5b6692b1::Z_N_PlanUnitState_0>>,
    f_entered: bool,
}
impl F_PlanUnitState {
    pub fn new(f_active: bool, f_wanted: super::Nullable<bool>, f_running: super::Nullable<super::Snapshot<crate::public_types::port_types_3adb5b6692b1::Z_N_PlanUnitState_0>>, f_entered: bool)->Self{Self{f_active, f_wanted, f_running, f_entered}}
    pub fn f_active(&self)->&bool{&self.f_active}
    pub fn f_wanted(&self)->&super::Nullable<bool>{&self.f_wanted}
    pub fn f_running(&self)->&super::Nullable<super::Snapshot<crate::public_types::port_types_3adb5b6692b1::Z_N_PlanUnitState_0>>{&self.f_running}
    pub fn f_entered(&self)->&bool{&self.f_entered}
}


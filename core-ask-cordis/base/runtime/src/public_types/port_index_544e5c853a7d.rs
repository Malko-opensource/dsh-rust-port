#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_RetainedItems<P_0: Clone> {
    identity: std::rc::Rc<()>,
    f_items: super::NativeArray<P_0>,
    f_truncated: bool,
    f_seen: f64,
    f_kept: f64,
    f_omitted: crate::public_types::port_index_544e5c853a7d::T_Omitted,
}
#[derive(Clone)] pub struct T_RetainedItems<P_0: Clone>(std::rc::Rc<std::cell::RefCell<D_RetainedItems<P_0>>>);
impl<P_0: Clone> T_RetainedItems<P_0> {
    pub fn new(f_items: super::NativeArray<P_0>, f_truncated: bool, f_seen: f64, f_kept: f64, f_omitted: crate::public_types::port_index_544e5c853a7d::T_Omitted)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_RetainedItems{identity: std::rc::Rc::new(()), f_items, f_truncated, f_seen, f_kept, f_omitted})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_items(&self)->super::NativeArray<P_0>{self.0.borrow().f_items.clone()}
    pub fn set_f_items(&self,value:super::NativeArray<P_0>){self.0.borrow_mut().f_items=value;}
    pub fn f_truncated(&self)->bool{self.0.borrow().f_truncated.clone()}
    pub fn set_f_truncated(&self,value:bool){self.0.borrow_mut().f_truncated=value;}
    pub fn f_seen(&self)->f64{self.0.borrow().f_seen.clone()}
    pub fn set_f_seen(&self,value:f64){self.0.borrow_mut().f_seen=value;}
    pub fn f_kept(&self)->f64{self.0.borrow().f_kept.clone()}
    pub fn set_f_kept(&self,value:f64){self.0.borrow_mut().f_kept=value;}
    pub fn f_omitted(&self)->crate::public_types::port_index_544e5c853a7d::T_Omitted{self.0.borrow().f_omitted.clone()}
    pub fn set_f_omitted(&self,value:crate::public_types::port_index_544e5c853a7d::T_Omitted){self.0.borrow_mut().f_omitted=value;}
}

struct B_N_Omitted_1 {
    identity: std::rc::Rc<()>,
    f_kind: crate::public_types::S_5acef923ee71bc5e25db9887343298cd16c035a802923db872c03dbf8a417caf,
}
#[derive(Clone)] pub struct N_Omitted_1(std::rc::Rc<std::cell::RefCell<B_N_Omitted_1>>);
impl N_Omitted_1 {
    pub fn new(f_kind: crate::public_types::S_5acef923ee71bc5e25db9887343298cd16c035a802923db872c03dbf8a417caf)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_Omitted_1{identity: std::rc::Rc::new(()), f_kind})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_kind(&self)->crate::public_types::S_5acef923ee71bc5e25db9887343298cd16c035a802923db872c03dbf8a417caf{self.0.borrow().f_kind.clone()}
    pub fn set_f_kind(&self,value:crate::public_types::S_5acef923ee71bc5e25db9887343298cd16c035a802923db872c03dbf8a417caf){self.0.borrow_mut().f_kind=value;}
}
pub struct Z_N_Omitted_1 {
    f_kind: crate::public_types::S_5acef923ee71bc5e25db9887343298cd16c035a802923db872c03dbf8a417caf,
}
impl Z_N_Omitted_1 {
    pub fn new(f_kind: crate::public_types::S_5acef923ee71bc5e25db9887343298cd16c035a802923db872c03dbf8a417caf)->Self{Self{f_kind}}
    pub fn f_kind(&self)->&crate::public_types::S_5acef923ee71bc5e25db9887343298cd16c035a802923db872c03dbf8a417caf{&self.f_kind}
}

struct B_N_Omitted_2 {
    identity: std::rc::Rc<()>,
    f_kind: crate::public_types::S_c9680df45a04a31d289589dee59ba91ccf7927d589105ff7a089fdd9a8f9e341,
    f_count: f64,
}
#[derive(Clone)] pub struct N_Omitted_2(std::rc::Rc<std::cell::RefCell<B_N_Omitted_2>>);
impl N_Omitted_2 {
    pub fn new(f_kind: crate::public_types::S_c9680df45a04a31d289589dee59ba91ccf7927d589105ff7a089fdd9a8f9e341, f_count: f64)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_Omitted_2{identity: std::rc::Rc::new(()), f_kind, f_count})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_kind(&self)->crate::public_types::S_c9680df45a04a31d289589dee59ba91ccf7927d589105ff7a089fdd9a8f9e341{self.0.borrow().f_kind.clone()}
    pub fn set_f_kind(&self,value:crate::public_types::S_c9680df45a04a31d289589dee59ba91ccf7927d589105ff7a089fdd9a8f9e341){self.0.borrow_mut().f_kind=value;}
    pub fn f_count(&self)->f64{self.0.borrow().f_count.clone()}
    pub fn set_f_count(&self,value:f64){self.0.borrow_mut().f_count=value;}
}
pub struct Z_N_Omitted_2 {
    f_kind: crate::public_types::S_c9680df45a04a31d289589dee59ba91ccf7927d589105ff7a089fdd9a8f9e341,
    f_count: f64,
}
impl Z_N_Omitted_2 {
    pub fn new(f_kind: crate::public_types::S_c9680df45a04a31d289589dee59ba91ccf7927d589105ff7a089fdd9a8f9e341, f_count: f64)->Self{Self{f_kind, f_count}}
    pub fn f_kind(&self)->&crate::public_types::S_c9680df45a04a31d289589dee59ba91ccf7927d589105ff7a089fdd9a8f9e341{&self.f_kind}
    pub fn f_count(&self)->&f64{&self.f_count}
}

struct B_N_Omitted_3 {
    identity: std::rc::Rc<()>,
    f_kind: crate::public_types::S_a69f50eee46e418afc253e05b3768b9e53f8c2beb44287e16aea3f2de18b700f,
}
#[derive(Clone)] pub struct N_Omitted_3(std::rc::Rc<std::cell::RefCell<B_N_Omitted_3>>);
impl N_Omitted_3 {
    pub fn new(f_kind: crate::public_types::S_a69f50eee46e418afc253e05b3768b9e53f8c2beb44287e16aea3f2de18b700f)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_Omitted_3{identity: std::rc::Rc::new(()), f_kind})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_kind(&self)->crate::public_types::S_a69f50eee46e418afc253e05b3768b9e53f8c2beb44287e16aea3f2de18b700f{self.0.borrow().f_kind.clone()}
    pub fn set_f_kind(&self,value:crate::public_types::S_a69f50eee46e418afc253e05b3768b9e53f8c2beb44287e16aea3f2de18b700f){self.0.borrow_mut().f_kind=value;}
}
pub struct Z_N_Omitted_3 {
    f_kind: crate::public_types::S_a69f50eee46e418afc253e05b3768b9e53f8c2beb44287e16aea3f2de18b700f,
}
impl Z_N_Omitted_3 {
    pub fn new(f_kind: crate::public_types::S_a69f50eee46e418afc253e05b3768b9e53f8c2beb44287e16aea3f2de18b700f)->Self{Self{f_kind}}
    pub fn f_kind(&self)->&crate::public_types::S_a69f50eee46e418afc253e05b3768b9e53f8c2beb44287e16aea3f2de18b700f{&self.f_kind}
}

#[derive(Clone)] pub enum U_Omitted_0 { V0(crate::public_types::port_index_544e5c853a7d::N_Omitted_1), V1(crate::public_types::port_index_544e5c853a7d::N_Omitted_2), V2(crate::public_types::port_index_544e5c853a7d::N_Omitted_3) }

pub enum R_U_Omitted_0 { V0(super::Snapshot<crate::public_types::port_index_544e5c853a7d::Z_N_Omitted_1>), V1(super::Snapshot<crate::public_types::port_index_544e5c853a7d::Z_N_Omitted_2>), V2(super::Snapshot<crate::public_types::port_index_544e5c853a7d::Z_N_Omitted_3>) }

pub type T_Omitted = crate::public_types::port_index_544e5c853a7d::U_Omitted_0;


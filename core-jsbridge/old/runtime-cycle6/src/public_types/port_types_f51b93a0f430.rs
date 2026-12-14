#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_SessionRecord {
    identity: std::rc::Rc<()>,
    f_header: crate::public_types::port_types_22a48cfd3f08::T_SessionHeader,
    f_live: bool,
    f_persisted: bool,
    f_formatStatus: super::MaybeMissing<crate::public_types::S_07a40ef197f50cc87e21c1578d427ba3b77ee48463ea33fb2f4e46579c662707>,
}
#[derive(Clone)] pub struct T_SessionRecord(std::rc::Rc<std::cell::RefCell<D_SessionRecord>>);
impl T_SessionRecord {
    pub fn new(f_header: crate::public_types::port_types_22a48cfd3f08::T_SessionHeader, f_live: bool, f_persisted: bool, f_formatStatus: super::MaybeMissing<crate::public_types::S_07a40ef197f50cc87e21c1578d427ba3b77ee48463ea33fb2f4e46579c662707>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_SessionRecord{identity: std::rc::Rc::new(()), f_header, f_live, f_persisted, f_formatStatus})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_header(&self)->crate::public_types::port_types_22a48cfd3f08::T_SessionHeader{self.0.borrow().f_header.clone()}
    pub fn set_f_header(&self,value:crate::public_types::port_types_22a48cfd3f08::T_SessionHeader){self.0.borrow_mut().f_header=value;}
    pub fn f_live(&self)->bool{self.0.borrow().f_live.clone()}
    pub fn set_f_live(&self,value:bool){self.0.borrow_mut().f_live=value;}
    pub fn f_persisted(&self)->bool{self.0.borrow().f_persisted.clone()}
    pub fn set_f_persisted(&self,value:bool){self.0.borrow_mut().f_persisted=value;}
    pub fn f_formatStatus(&self)->super::MaybeMissing<crate::public_types::S_07a40ef197f50cc87e21c1578d427ba3b77ee48463ea33fb2f4e46579c662707>{self.0.borrow().f_formatStatus.clone()}
    pub fn set_f_formatStatus(&self,value:super::MaybeMissing<crate::public_types::S_07a40ef197f50cc87e21c1578d427ba3b77ee48463ea33fb2f4e46579c662707>){self.0.borrow_mut().f_formatStatus=value;}
}
pub struct F_SessionRecord {
    f_header: super::Snapshot<crate::public_types::port_types_22a48cfd3f08::F_SessionHeader>,
    f_live: bool,
    f_persisted: bool,
    f_formatStatus: super::MaybeMissing<crate::public_types::S_07a40ef197f50cc87e21c1578d427ba3b77ee48463ea33fb2f4e46579c662707>,
}
impl F_SessionRecord {
    pub fn new(f_header: super::Snapshot<crate::public_types::port_types_22a48cfd3f08::F_SessionHeader>, f_live: bool, f_persisted: bool, f_formatStatus: super::MaybeMissing<crate::public_types::S_07a40ef197f50cc87e21c1578d427ba3b77ee48463ea33fb2f4e46579c662707>)->Self{Self{f_header, f_live, f_persisted, f_formatStatus}}
    pub fn f_header(&self)->&super::Snapshot<crate::public_types::port_types_22a48cfd3f08::F_SessionHeader>{&self.f_header}
    pub fn f_live(&self)->&bool{&self.f_live}
    pub fn f_persisted(&self)->&bool{&self.f_persisted}
    pub fn f_formatStatus(&self)->&super::MaybeMissing<crate::public_types::S_07a40ef197f50cc87e21c1578d427ba3b77ee48463ea33fb2f4e46579c662707>{&self.f_formatStatus}
}

struct D_SessionLineageNode {
    identity: std::rc::Rc<()>,
    f_session: crate::public_types::port_types_f51b93a0f430::T_SessionRecord,
    f_descendants: super::NativeArray<crate::public_types::port_types_f51b93a0f430::T_SessionLineageNode>,
}
#[derive(Clone)] pub struct T_SessionLineageNode(std::rc::Rc<std::cell::RefCell<D_SessionLineageNode>>);
impl T_SessionLineageNode {
    pub fn new(f_session: crate::public_types::port_types_f51b93a0f430::T_SessionRecord, f_descendants: super::NativeArray<crate::public_types::port_types_f51b93a0f430::T_SessionLineageNode>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_SessionLineageNode{identity: std::rc::Rc::new(()), f_session, f_descendants})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_session(&self)->crate::public_types::port_types_f51b93a0f430::T_SessionRecord{self.0.borrow().f_session.clone()}
    pub fn set_f_session(&self,value:crate::public_types::port_types_f51b93a0f430::T_SessionRecord){self.0.borrow_mut().f_session=value;}
    pub fn f_descendants(&self)->super::NativeArray<crate::public_types::port_types_f51b93a0f430::T_SessionLineageNode>{self.0.borrow().f_descendants.clone()}
    pub fn set_f_descendants(&self,value:super::NativeArray<crate::public_types::port_types_f51b93a0f430::T_SessionLineageNode>){self.0.borrow_mut().f_descendants=value;}
}

struct B_N_SessionLineageTrace_1 {
    identity: std::rc::Rc<()>,
    f_target: crate::public_types::port_types_f51b93a0f430::T_SessionRecord,
    f_ancestors: super::NativeArray<crate::public_types::port_types_f51b93a0f430::T_SessionRecord>,
    f_descendants: super::NativeArray<crate::public_types::port_types_f51b93a0f430::T_SessionLineageNode>,
    f_complete: crate::wire::LiteralBool<true>,
    f_root: crate::public_types::port_types_f51b93a0f430::T_SessionRecord,
}
#[derive(Clone)] pub struct N_SessionLineageTrace_1(std::rc::Rc<std::cell::RefCell<B_N_SessionLineageTrace_1>>);
impl N_SessionLineageTrace_1 {
    pub fn new(f_target: crate::public_types::port_types_f51b93a0f430::T_SessionRecord, f_ancestors: super::NativeArray<crate::public_types::port_types_f51b93a0f430::T_SessionRecord>, f_descendants: super::NativeArray<crate::public_types::port_types_f51b93a0f430::T_SessionLineageNode>, f_complete: crate::wire::LiteralBool<true>, f_root: crate::public_types::port_types_f51b93a0f430::T_SessionRecord)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_SessionLineageTrace_1{identity: std::rc::Rc::new(()), f_target, f_ancestors, f_descendants, f_complete, f_root})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_target(&self)->crate::public_types::port_types_f51b93a0f430::T_SessionRecord{self.0.borrow().f_target.clone()}
    pub fn set_f_target(&self,value:crate::public_types::port_types_f51b93a0f430::T_SessionRecord){self.0.borrow_mut().f_target=value;}
    pub fn f_ancestors(&self)->super::NativeArray<crate::public_types::port_types_f51b93a0f430::T_SessionRecord>{self.0.borrow().f_ancestors.clone()}
    pub fn set_f_ancestors(&self,value:super::NativeArray<crate::public_types::port_types_f51b93a0f430::T_SessionRecord>){self.0.borrow_mut().f_ancestors=value;}
    pub fn f_descendants(&self)->super::NativeArray<crate::public_types::port_types_f51b93a0f430::T_SessionLineageNode>{self.0.borrow().f_descendants.clone()}
    pub fn set_f_descendants(&self,value:super::NativeArray<crate::public_types::port_types_f51b93a0f430::T_SessionLineageNode>){self.0.borrow_mut().f_descendants=value;}
    pub fn f_complete(&self)->crate::wire::LiteralBool<true>{self.0.borrow().f_complete.clone()}
    pub fn set_f_complete(&self,value:crate::wire::LiteralBool<true>){self.0.borrow_mut().f_complete=value;}
    pub fn f_root(&self)->crate::public_types::port_types_f51b93a0f430::T_SessionRecord{self.0.borrow().f_root.clone()}
    pub fn set_f_root(&self,value:crate::public_types::port_types_f51b93a0f430::T_SessionRecord){self.0.borrow_mut().f_root=value;}
}

struct B_N_SessionLineageTrace_2 {
    identity: std::rc::Rc<()>,
    f_target: crate::public_types::port_types_f51b93a0f430::T_SessionRecord,
    f_ancestors: super::NativeArray<crate::public_types::port_types_f51b93a0f430::T_SessionRecord>,
    f_descendants: super::NativeArray<crate::public_types::port_types_f51b93a0f430::T_SessionLineageNode>,
    f_complete: crate::wire::LiteralBool<false>,
    f_unresolvedParentId: crate::brands::port_types_22a48cfd3f08::T_SessionId,
}
#[derive(Clone)] pub struct N_SessionLineageTrace_2(std::rc::Rc<std::cell::RefCell<B_N_SessionLineageTrace_2>>);
impl N_SessionLineageTrace_2 {
    pub fn new(f_target: crate::public_types::port_types_f51b93a0f430::T_SessionRecord, f_ancestors: super::NativeArray<crate::public_types::port_types_f51b93a0f430::T_SessionRecord>, f_descendants: super::NativeArray<crate::public_types::port_types_f51b93a0f430::T_SessionLineageNode>, f_complete: crate::wire::LiteralBool<false>, f_unresolvedParentId: crate::brands::port_types_22a48cfd3f08::T_SessionId)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_SessionLineageTrace_2{identity: std::rc::Rc::new(()), f_target, f_ancestors, f_descendants, f_complete, f_unresolvedParentId})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_target(&self)->crate::public_types::port_types_f51b93a0f430::T_SessionRecord{self.0.borrow().f_target.clone()}
    pub fn set_f_target(&self,value:crate::public_types::port_types_f51b93a0f430::T_SessionRecord){self.0.borrow_mut().f_target=value;}
    pub fn f_ancestors(&self)->super::NativeArray<crate::public_types::port_types_f51b93a0f430::T_SessionRecord>{self.0.borrow().f_ancestors.clone()}
    pub fn set_f_ancestors(&self,value:super::NativeArray<crate::public_types::port_types_f51b93a0f430::T_SessionRecord>){self.0.borrow_mut().f_ancestors=value;}
    pub fn f_descendants(&self)->super::NativeArray<crate::public_types::port_types_f51b93a0f430::T_SessionLineageNode>{self.0.borrow().f_descendants.clone()}
    pub fn set_f_descendants(&self,value:super::NativeArray<crate::public_types::port_types_f51b93a0f430::T_SessionLineageNode>){self.0.borrow_mut().f_descendants=value;}
    pub fn f_complete(&self)->crate::wire::LiteralBool<false>{self.0.borrow().f_complete.clone()}
    pub fn set_f_complete(&self,value:crate::wire::LiteralBool<false>){self.0.borrow_mut().f_complete=value;}
    pub fn f_unresolvedParentId(&self)->crate::brands::port_types_22a48cfd3f08::T_SessionId{self.0.borrow().f_unresolvedParentId.clone()}
    pub fn set_f_unresolvedParentId(&self,value:crate::brands::port_types_22a48cfd3f08::T_SessionId){self.0.borrow_mut().f_unresolvedParentId=value;}
}

#[derive(Clone)] pub enum U_SessionLineageTrace_0 { V0(crate::public_types::port_types_f51b93a0f430::N_SessionLineageTrace_1), V1(crate::public_types::port_types_f51b93a0f430::N_SessionLineageTrace_2) }

pub type T_SessionLineageTrace = crate::public_types::port_types_f51b93a0f430::U_SessionLineageTrace_0;

struct D_SessionTitleObservation {
    identity: std::rc::Rc<()>,
    f_session: crate::public_types::port_types_22a48cfd3f08::T_SessionHeader,
    f_title: super::MaybeMissing<crate::public_types::port_types_3c6919c1ca5e::T_SessionTitleSnapshot>,
}
#[derive(Clone)] pub struct T_SessionTitleObservation(std::rc::Rc<std::cell::RefCell<D_SessionTitleObservation>>);
impl T_SessionTitleObservation {
    pub fn new(f_session: crate::public_types::port_types_22a48cfd3f08::T_SessionHeader, f_title: super::MaybeMissing<crate::public_types::port_types_3c6919c1ca5e::T_SessionTitleSnapshot>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_SessionTitleObservation{identity: std::rc::Rc::new(()), f_session, f_title})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_session(&self)->crate::public_types::port_types_22a48cfd3f08::T_SessionHeader{self.0.borrow().f_session.clone()}
    pub fn set_f_session(&self,value:crate::public_types::port_types_22a48cfd3f08::T_SessionHeader){self.0.borrow_mut().f_session=value;}
    pub fn f_title(&self)->super::MaybeMissing<crate::public_types::port_types_3c6919c1ca5e::T_SessionTitleSnapshot>{self.0.borrow().f_title.clone()}
    pub fn set_f_title(&self,value:super::MaybeMissing<crate::public_types::port_types_3c6919c1ca5e::T_SessionTitleSnapshot>){self.0.borrow_mut().f_title=value;}
}
pub struct F_SessionTitleObservation {
    f_session: super::Snapshot<crate::public_types::port_types_22a48cfd3f08::F_SessionHeader>,
    f_title: super::MaybeMissing<super::Snapshot<crate::public_types::port_types_3c6919c1ca5e::F_SessionTitleSnapshot>>,
}
impl F_SessionTitleObservation {
    pub fn new(f_session: super::Snapshot<crate::public_types::port_types_22a48cfd3f08::F_SessionHeader>, f_title: super::MaybeMissing<super::Snapshot<crate::public_types::port_types_3c6919c1ca5e::F_SessionTitleSnapshot>>)->Self{Self{f_session, f_title}}
    pub fn f_session(&self)->&super::Snapshot<crate::public_types::port_types_22a48cfd3f08::F_SessionHeader>{&self.f_session}
    pub fn f_title(&self)->&super::MaybeMissing<super::Snapshot<crate::public_types::port_types_3c6919c1ca5e::F_SessionTitleSnapshot>>{&self.f_title}
}

struct B_N_SessionTitleObservationResult_1 {
    identity: std::rc::Rc<()>,
    f_sessionId: crate::brands::port_types_22a48cfd3f08::T_SessionId,
    f_status: crate::public_types::S_ad1f6a1cad0a40ef361cad9758025e1674055f2798d345d99f8004e314ecaa14,
    f_value: crate::public_types::port_types_f51b93a0f430::T_SessionTitleObservation,
}
#[derive(Clone)] pub struct N_SessionTitleObservationResult_1(std::rc::Rc<std::cell::RefCell<B_N_SessionTitleObservationResult_1>>);
impl N_SessionTitleObservationResult_1 {
    pub fn new(f_sessionId: crate::brands::port_types_22a48cfd3f08::T_SessionId, f_status: crate::public_types::S_ad1f6a1cad0a40ef361cad9758025e1674055f2798d345d99f8004e314ecaa14, f_value: crate::public_types::port_types_f51b93a0f430::T_SessionTitleObservation)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_SessionTitleObservationResult_1{identity: std::rc::Rc::new(()), f_sessionId, f_status, f_value})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_sessionId(&self)->crate::brands::port_types_22a48cfd3f08::T_SessionId{self.0.borrow().f_sessionId.clone()}
    pub fn set_f_sessionId(&self,value:crate::brands::port_types_22a48cfd3f08::T_SessionId){self.0.borrow_mut().f_sessionId=value;}
    pub fn f_status(&self)->crate::public_types::S_ad1f6a1cad0a40ef361cad9758025e1674055f2798d345d99f8004e314ecaa14{self.0.borrow().f_status.clone()}
    pub fn set_f_status(&self,value:crate::public_types::S_ad1f6a1cad0a40ef361cad9758025e1674055f2798d345d99f8004e314ecaa14){self.0.borrow_mut().f_status=value;}
    pub fn f_value(&self)->crate::public_types::port_types_f51b93a0f430::T_SessionTitleObservation{self.0.borrow().f_value.clone()}
    pub fn set_f_value(&self,value:crate::public_types::port_types_f51b93a0f430::T_SessionTitleObservation){self.0.borrow_mut().f_value=value;}
}
pub struct Z_N_SessionTitleObservationResult_1 {
    f_sessionId: crate::brands::port_types_22a48cfd3f08::T_SessionId,
    f_status: crate::public_types::S_ad1f6a1cad0a40ef361cad9758025e1674055f2798d345d99f8004e314ecaa14,
    f_value: super::Snapshot<crate::public_types::port_types_f51b93a0f430::F_SessionTitleObservation>,
}
impl Z_N_SessionTitleObservationResult_1 {
    pub fn new(f_sessionId: crate::brands::port_types_22a48cfd3f08::T_SessionId, f_status: crate::public_types::S_ad1f6a1cad0a40ef361cad9758025e1674055f2798d345d99f8004e314ecaa14, f_value: super::Snapshot<crate::public_types::port_types_f51b93a0f430::F_SessionTitleObservation>)->Self{Self{f_sessionId, f_status, f_value}}
    pub fn f_sessionId(&self)->&crate::brands::port_types_22a48cfd3f08::T_SessionId{&self.f_sessionId}
    pub fn f_status(&self)->&crate::public_types::S_ad1f6a1cad0a40ef361cad9758025e1674055f2798d345d99f8004e314ecaa14{&self.f_status}
    pub fn f_value(&self)->&super::Snapshot<crate::public_types::port_types_f51b93a0f430::F_SessionTitleObservation>{&self.f_value}
}

struct B_N_SessionTitleObservationResult_2 {
    identity: std::rc::Rc<()>,
    f_sessionId: crate::brands::port_types_22a48cfd3f08::T_SessionId,
    f_status: crate::public_types::S_4d81e68418f14b77bf71a2399ffdd7799ef849dbf2366d526c7556a1971262f3,
    f_reason: super::Unknown,
}
#[derive(Clone)] pub struct N_SessionTitleObservationResult_2(std::rc::Rc<std::cell::RefCell<B_N_SessionTitleObservationResult_2>>);
impl N_SessionTitleObservationResult_2 {
    pub fn new(f_sessionId: crate::brands::port_types_22a48cfd3f08::T_SessionId, f_status: crate::public_types::S_4d81e68418f14b77bf71a2399ffdd7799ef849dbf2366d526c7556a1971262f3, f_reason: super::Unknown)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_SessionTitleObservationResult_2{identity: std::rc::Rc::new(()), f_sessionId, f_status, f_reason})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_sessionId(&self)->crate::brands::port_types_22a48cfd3f08::T_SessionId{self.0.borrow().f_sessionId.clone()}
    pub fn set_f_sessionId(&self,value:crate::brands::port_types_22a48cfd3f08::T_SessionId){self.0.borrow_mut().f_sessionId=value;}
    pub fn f_status(&self)->crate::public_types::S_4d81e68418f14b77bf71a2399ffdd7799ef849dbf2366d526c7556a1971262f3{self.0.borrow().f_status.clone()}
    pub fn set_f_status(&self,value:crate::public_types::S_4d81e68418f14b77bf71a2399ffdd7799ef849dbf2366d526c7556a1971262f3){self.0.borrow_mut().f_status=value;}
    pub fn f_reason(&self)->super::Unknown{self.0.borrow().f_reason.clone()}
    pub fn set_f_reason(&self,value:super::Unknown){self.0.borrow_mut().f_reason=value;}
}

#[derive(Clone)] pub enum U_SessionTitleObservationResult_0 { V0(crate::public_types::port_types_f51b93a0f430::N_SessionTitleObservationResult_1), V1(crate::public_types::port_types_f51b93a0f430::N_SessionTitleObservationResult_2) }

pub type T_SessionTitleObservationResult = crate::public_types::port_types_f51b93a0f430::U_SessionTitleObservationResult_0;

struct D_SessionSearchPage<P_0: Clone> {
    identity: std::rc::Rc<()>,
    f_items: super::ReadonlyArray<P_0>,
    f_nextCursor: super::MaybeMissing<crate::brands::port_cursor_f75c554c5312::T_SessionSearchCursor>,
}
#[derive(Clone)] pub struct T_SessionSearchPage<P_0: Clone>(std::rc::Rc<std::cell::RefCell<D_SessionSearchPage<P_0>>>);
impl<P_0: Clone> T_SessionSearchPage<P_0> {
    pub fn new(f_items: super::ReadonlyArray<P_0>, f_nextCursor: super::MaybeMissing<crate::brands::port_cursor_f75c554c5312::T_SessionSearchCursor>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_SessionSearchPage{identity: std::rc::Rc::new(()), f_items, f_nextCursor})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_items(&self)->super::ReadonlyArray<P_0>{self.0.borrow().f_items.clone()}
    pub fn set_f_items(&self,value:super::ReadonlyArray<P_0>){self.0.borrow_mut().f_items=value;}
    pub fn f_nextCursor(&self)->super::MaybeMissing<crate::brands::port_cursor_f75c554c5312::T_SessionSearchCursor>{self.0.borrow().f_nextCursor.clone()}
    pub fn set_f_nextCursor(&self,value:super::MaybeMissing<crate::brands::port_cursor_f75c554c5312::T_SessionSearchCursor>){self.0.borrow_mut().f_nextCursor=value;}
}


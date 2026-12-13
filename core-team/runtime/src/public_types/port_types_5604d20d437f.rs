#![allow(non_snake_case,non_camel_case_types,dead_code)]

#[derive(Clone)] pub enum U_CredentialRecord_0 { V0(crate::public_types::port_types_5604d20d437f::T_ApiKeyRecord), V1(crate::public_types::port_types_5604d20d437f::T_GrantRecord) }

pub type T_CredentialRecord = crate::public_types::port_types_5604d20d437f::U_CredentialRecord_0;

struct D_ApiKeyRecord {
    identity: std::rc::Rc<()>,
    f_kind: crate::public_types::S_7d96278423bf22380d01a0755fcda7af2c389caf2e64153345467b962a05b780,
    f_key: super::MaybeMissing<crate::wire::WireText>,
    f_env: super::MaybeMissing<super::ReadonlyDictionary<crate::wire::WireText>>,
}
#[derive(Clone)] pub struct T_ApiKeyRecord(std::rc::Rc<std::cell::RefCell<D_ApiKeyRecord>>);
impl T_ApiKeyRecord {
    pub fn new(f_kind: crate::public_types::S_7d96278423bf22380d01a0755fcda7af2c389caf2e64153345467b962a05b780, f_key: super::MaybeMissing<crate::wire::WireText>, f_env: super::MaybeMissing<super::ReadonlyDictionary<crate::wire::WireText>>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_ApiKeyRecord{identity: std::rc::Rc::new(()), f_kind, f_key, f_env})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_kind(&self)->crate::public_types::S_7d96278423bf22380d01a0755fcda7af2c389caf2e64153345467b962a05b780{self.0.borrow().f_kind.clone()}
    pub fn f_key(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_key.clone()}
    pub fn f_env(&self)->super::MaybeMissing<super::ReadonlyDictionary<crate::wire::WireText>>{self.0.borrow().f_env.clone()}
}

struct D_GrantRecord {
    identity: std::rc::Rc<()>,
    f_kind: crate::public_types::S_07c8d8892461f433b712eedd21261ddd99d56b27b1ef8eb101a51aef5e8dc66c,
    f_payload: super::Unknown,
}
#[derive(Clone)] pub struct T_GrantRecord(std::rc::Rc<std::cell::RefCell<D_GrantRecord>>);
impl T_GrantRecord {
    pub fn new(f_kind: crate::public_types::S_07c8d8892461f433b712eedd21261ddd99d56b27b1ef8eb101a51aef5e8dc66c, f_payload: super::Unknown)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_GrantRecord{identity: std::rc::Rc::new(()), f_kind, f_payload})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_kind(&self)->crate::public_types::S_07c8d8892461f433b712eedd21261ddd99d56b27b1ef8eb101a51aef5e8dc66c{self.0.borrow().f_kind.clone()}
    pub fn f_payload(&self)->super::Unknown{self.0.borrow().f_payload.clone()}
}


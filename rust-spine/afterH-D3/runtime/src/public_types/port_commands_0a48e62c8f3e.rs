#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct B_N_ClientSourceResult_1 {
    identity: std::rc::Rc<()>,
    f_op: crate::public_types::S_c4a65b1f215de805057e9b3bb65e8dc75731b346183deea7b1f3435a2f93574a,
    f_scripts: super::ReadonlyArray<crate::public_types::port_commands_0a48e62c8f3e::T_ClientScriptDescriptor>,
}
#[derive(Clone)] pub struct N_ClientSourceResult_1(std::rc::Rc<std::cell::RefCell<B_N_ClientSourceResult_1>>);
impl N_ClientSourceResult_1 {
    pub fn new(f_op: crate::public_types::S_c4a65b1f215de805057e9b3bb65e8dc75731b346183deea7b1f3435a2f93574a, f_scripts: super::ReadonlyArray<crate::public_types::port_commands_0a48e62c8f3e::T_ClientScriptDescriptor>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_ClientSourceResult_1{identity: std::rc::Rc::new(()), f_op, f_scripts})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_op(&self)->crate::public_types::S_c4a65b1f215de805057e9b3bb65e8dc75731b346183deea7b1f3435a2f93574a{self.0.borrow().f_op.clone()}
    pub fn f_scripts(&self)->super::ReadonlyArray<crate::public_types::port_commands_0a48e62c8f3e::T_ClientScriptDescriptor>{self.0.borrow().f_scripts.clone()}
}
pub struct Z_N_ClientSourceResult_1 {
    f_op: crate::public_types::S_c4a65b1f215de805057e9b3bb65e8dc75731b346183deea7b1f3435a2f93574a,
    f_scripts: super::FrozenArray<super::Snapshot<crate::public_types::port_commands_0a48e62c8f3e::Z_N_ClientScriptDescriptor_0_Own>>,
}
impl Z_N_ClientSourceResult_1 {
    pub fn new(f_op: crate::public_types::S_c4a65b1f215de805057e9b3bb65e8dc75731b346183deea7b1f3435a2f93574a, f_scripts: super::FrozenArray<super::Snapshot<crate::public_types::port_commands_0a48e62c8f3e::Z_N_ClientScriptDescriptor_0_Own>>)->Self{Self{f_op, f_scripts}}
    pub fn f_op(&self)->&crate::public_types::S_c4a65b1f215de805057e9b3bb65e8dc75731b346183deea7b1f3435a2f93574a{&self.f_op}
    pub fn f_scripts(&self)->&super::FrozenArray<super::Snapshot<crate::public_types::port_commands_0a48e62c8f3e::Z_N_ClientScriptDescriptor_0_Own>>{&self.f_scripts}
}

struct B_N_ClientSourceResult_2 {
    identity: std::rc::Rc<()>,
    f_op: crate::public_types::S_5c0f4cfc9c66a37211c759c65d6095a9a572622ef64d8c30a08014f95b929989,
    f_scriptKey: crate::public_types::port_ids_3b62ccdb4536::T_RuntimeScriptKey,
    f_content: crate::contracts::port_commands_0a48e62c8f3e::T_ClientSourceContentKind,
    f_available: crate::wire::LiteralBool<false>,
}
#[derive(Clone)] pub struct N_ClientSourceResult_2(std::rc::Rc<std::cell::RefCell<B_N_ClientSourceResult_2>>);
impl N_ClientSourceResult_2 {
    pub fn new(f_op: crate::public_types::S_5c0f4cfc9c66a37211c759c65d6095a9a572622ef64d8c30a08014f95b929989, f_scriptKey: crate::public_types::port_ids_3b62ccdb4536::T_RuntimeScriptKey, f_content: crate::contracts::port_commands_0a48e62c8f3e::T_ClientSourceContentKind, f_available: crate::wire::LiteralBool<false>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_ClientSourceResult_2{identity: std::rc::Rc::new(()), f_op, f_scriptKey, f_content, f_available})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_op(&self)->crate::public_types::S_5c0f4cfc9c66a37211c759c65d6095a9a572622ef64d8c30a08014f95b929989{self.0.borrow().f_op.clone()}
    pub fn f_scriptKey(&self)->crate::public_types::port_ids_3b62ccdb4536::T_RuntimeScriptKey{self.0.borrow().f_scriptKey.clone()}
    pub fn f_content(&self)->crate::contracts::port_commands_0a48e62c8f3e::T_ClientSourceContentKind{self.0.borrow().f_content.clone()}
    pub fn f_available(&self)->crate::wire::LiteralBool<false>{self.0.borrow().f_available.clone()}
}
pub struct Z_N_ClientSourceResult_2 {
    f_op: crate::public_types::S_5c0f4cfc9c66a37211c759c65d6095a9a572622ef64d8c30a08014f95b929989,
    f_scriptKey: crate::public_types::port_ids_3b62ccdb4536::T_RuntimeScriptKey,
    f_content: crate::contracts::port_commands_0a48e62c8f3e::T_ClientSourceContentKind,
    f_available: crate::wire::LiteralBool<false>,
}
impl Z_N_ClientSourceResult_2 {
    pub fn new(f_op: crate::public_types::S_5c0f4cfc9c66a37211c759c65d6095a9a572622ef64d8c30a08014f95b929989, f_scriptKey: crate::public_types::port_ids_3b62ccdb4536::T_RuntimeScriptKey, f_content: crate::contracts::port_commands_0a48e62c8f3e::T_ClientSourceContentKind, f_available: crate::wire::LiteralBool<false>)->Self{Self{f_op, f_scriptKey, f_content, f_available}}
    pub fn f_op(&self)->&crate::public_types::S_5c0f4cfc9c66a37211c759c65d6095a9a572622ef64d8c30a08014f95b929989{&self.f_op}
    pub fn f_scriptKey(&self)->&crate::public_types::port_ids_3b62ccdb4536::T_RuntimeScriptKey{&self.f_scriptKey}
    pub fn f_content(&self)->&crate::contracts::port_commands_0a48e62c8f3e::T_ClientSourceContentKind{&self.f_content}
    pub fn f_available(&self)->&crate::wire::LiteralBool<false>{&self.f_available}
}

struct B_N_ClientSourceResult_3 {
    identity: std::rc::Rc<()>,
    f_op: crate::public_types::S_5c0f4cfc9c66a37211c759c65d6095a9a572622ef64d8c30a08014f95b929989,
    f_scriptKey: crate::public_types::port_ids_3b62ccdb4536::T_RuntimeScriptKey,
    f_content: crate::contracts::port_commands_0a48e62c8f3e::T_ClientSourceContentKind,
    f_available: crate::wire::LiteralBool<true>,
    f_offset: f64,
    f_nextOffset: f64,
    f_data: crate::wire::WireText,
    f_eof: bool,
}
#[derive(Clone)] pub struct N_ClientSourceResult_3(std::rc::Rc<std::cell::RefCell<B_N_ClientSourceResult_3>>);
impl N_ClientSourceResult_3 {
    pub fn new(f_op: crate::public_types::S_5c0f4cfc9c66a37211c759c65d6095a9a572622ef64d8c30a08014f95b929989, f_scriptKey: crate::public_types::port_ids_3b62ccdb4536::T_RuntimeScriptKey, f_content: crate::contracts::port_commands_0a48e62c8f3e::T_ClientSourceContentKind, f_available: crate::wire::LiteralBool<true>, f_offset: f64, f_nextOffset: f64, f_data: crate::wire::WireText, f_eof: bool)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_ClientSourceResult_3{identity: std::rc::Rc::new(()), f_op, f_scriptKey, f_content, f_available, f_offset, f_nextOffset, f_data, f_eof})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_op(&self)->crate::public_types::S_5c0f4cfc9c66a37211c759c65d6095a9a572622ef64d8c30a08014f95b929989{self.0.borrow().f_op.clone()}
    pub fn f_scriptKey(&self)->crate::public_types::port_ids_3b62ccdb4536::T_RuntimeScriptKey{self.0.borrow().f_scriptKey.clone()}
    pub fn f_content(&self)->crate::contracts::port_commands_0a48e62c8f3e::T_ClientSourceContentKind{self.0.borrow().f_content.clone()}
    pub fn f_available(&self)->crate::wire::LiteralBool<true>{self.0.borrow().f_available.clone()}
    pub fn f_offset(&self)->f64{self.0.borrow().f_offset.clone()}
    pub fn f_nextOffset(&self)->f64{self.0.borrow().f_nextOffset.clone()}
    pub fn f_data(&self)->crate::wire::WireText{self.0.borrow().f_data.clone()}
    pub fn f_eof(&self)->bool{self.0.borrow().f_eof.clone()}
}
pub struct Z_N_ClientSourceResult_3 {
    f_op: crate::public_types::S_5c0f4cfc9c66a37211c759c65d6095a9a572622ef64d8c30a08014f95b929989,
    f_scriptKey: crate::public_types::port_ids_3b62ccdb4536::T_RuntimeScriptKey,
    f_content: crate::contracts::port_commands_0a48e62c8f3e::T_ClientSourceContentKind,
    f_available: crate::wire::LiteralBool<true>,
    f_offset: f64,
    f_nextOffset: f64,
    f_data: crate::wire::WireText,
    f_eof: bool,
}
impl Z_N_ClientSourceResult_3 {
    pub fn new(f_op: crate::public_types::S_5c0f4cfc9c66a37211c759c65d6095a9a572622ef64d8c30a08014f95b929989, f_scriptKey: crate::public_types::port_ids_3b62ccdb4536::T_RuntimeScriptKey, f_content: crate::contracts::port_commands_0a48e62c8f3e::T_ClientSourceContentKind, f_available: crate::wire::LiteralBool<true>, f_offset: f64, f_nextOffset: f64, f_data: crate::wire::WireText, f_eof: bool)->Self{Self{f_op, f_scriptKey, f_content, f_available, f_offset, f_nextOffset, f_data, f_eof}}
    pub fn f_op(&self)->&crate::public_types::S_5c0f4cfc9c66a37211c759c65d6095a9a572622ef64d8c30a08014f95b929989{&self.f_op}
    pub fn f_scriptKey(&self)->&crate::public_types::port_ids_3b62ccdb4536::T_RuntimeScriptKey{&self.f_scriptKey}
    pub fn f_content(&self)->&crate::contracts::port_commands_0a48e62c8f3e::T_ClientSourceContentKind{&self.f_content}
    pub fn f_available(&self)->&crate::wire::LiteralBool<true>{&self.f_available}
    pub fn f_offset(&self)->&f64{&self.f_offset}
    pub fn f_nextOffset(&self)->&f64{&self.f_nextOffset}
    pub fn f_data(&self)->&crate::wire::WireText{&self.f_data}
    pub fn f_eof(&self)->&bool{&self.f_eof}
}

#[derive(Clone)] pub enum U_ClientSourceResult_0 { V0(crate::public_types::port_commands_0a48e62c8f3e::N_ClientSourceResult_1), V1(crate::public_types::port_commands_0a48e62c8f3e::N_ClientSourceResult_2), V2(crate::public_types::port_commands_0a48e62c8f3e::N_ClientSourceResult_3) }

pub enum R_U_ClientSourceResult_0 { V0(super::Snapshot<crate::public_types::port_commands_0a48e62c8f3e::Z_N_ClientSourceResult_1>), V1(super::Snapshot<crate::public_types::port_commands_0a48e62c8f3e::Z_N_ClientSourceResult_2>), V2(super::Snapshot<crate::public_types::port_commands_0a48e62c8f3e::Z_N_ClientSourceResult_3>) }

pub type T_ClientSourceResult = crate::public_types::port_commands_0a48e62c8f3e::U_ClientSourceResult_0;

struct B_N_ClientScriptDescriptor_0_Own {
    identity: std::rc::Rc<()>,
    f_scriptKey: crate::public_types::port_ids_3b62ccdb4536::T_RuntimeScriptKey,
    f_url: crate::wire::WireText,
    f_hash: crate::wire::WireText,
    f_buildId: super::MaybeMissing<crate::wire::WireText>,
    f_sourceMapUrl: super::MaybeMissing<crate::wire::WireText>,
    f_startLine: f64,
    f_startColumn: f64,
    f_endLine: f64,
    f_endColumn: f64,
    f_isModule: super::MaybeMissing<bool>,
    f_length: super::MaybeMissing<f64>,
}
#[derive(Clone)] pub struct N_ClientScriptDescriptor_0_Own(std::rc::Rc<std::cell::RefCell<B_N_ClientScriptDescriptor_0_Own>>);
impl N_ClientScriptDescriptor_0_Own {
    pub fn new(f_scriptKey: crate::public_types::port_ids_3b62ccdb4536::T_RuntimeScriptKey, f_url: crate::wire::WireText, f_hash: crate::wire::WireText, f_buildId: super::MaybeMissing<crate::wire::WireText>, f_sourceMapUrl: super::MaybeMissing<crate::wire::WireText>, f_startLine: f64, f_startColumn: f64, f_endLine: f64, f_endColumn: f64, f_isModule: super::MaybeMissing<bool>, f_length: super::MaybeMissing<f64>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_ClientScriptDescriptor_0_Own{identity: std::rc::Rc::new(()), f_scriptKey, f_url, f_hash, f_buildId, f_sourceMapUrl, f_startLine, f_startColumn, f_endLine, f_endColumn, f_isModule, f_length})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_scriptKey(&self)->crate::public_types::port_ids_3b62ccdb4536::T_RuntimeScriptKey{self.0.borrow().f_scriptKey.clone()}
    pub fn f_url(&self)->crate::wire::WireText{self.0.borrow().f_url.clone()}
    pub fn f_hash(&self)->crate::wire::WireText{self.0.borrow().f_hash.clone()}
    pub fn f_buildId(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_buildId.clone()}
    pub fn f_sourceMapUrl(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_sourceMapUrl.clone()}
    pub fn f_startLine(&self)->f64{self.0.borrow().f_startLine.clone()}
    pub fn f_startColumn(&self)->f64{self.0.borrow().f_startColumn.clone()}
    pub fn f_endLine(&self)->f64{self.0.borrow().f_endLine.clone()}
    pub fn f_endColumn(&self)->f64{self.0.borrow().f_endColumn.clone()}
    pub fn f_isModule(&self)->super::MaybeMissing<bool>{self.0.borrow().f_isModule.clone()}
    pub fn f_length(&self)->super::MaybeMissing<f64>{self.0.borrow().f_length.clone()}
}
pub struct Z_N_ClientScriptDescriptor_0_Own {
    f_scriptKey: crate::public_types::port_ids_3b62ccdb4536::T_RuntimeScriptKey,
    f_url: crate::wire::WireText,
    f_hash: crate::wire::WireText,
    f_buildId: super::MaybeMissing<crate::wire::WireText>,
    f_sourceMapUrl: super::MaybeMissing<crate::wire::WireText>,
    f_startLine: f64,
    f_startColumn: f64,
    f_endLine: f64,
    f_endColumn: f64,
    f_isModule: super::MaybeMissing<bool>,
    f_length: super::MaybeMissing<f64>,
}
impl Z_N_ClientScriptDescriptor_0_Own {
    pub fn new(f_scriptKey: crate::public_types::port_ids_3b62ccdb4536::T_RuntimeScriptKey, f_url: crate::wire::WireText, f_hash: crate::wire::WireText, f_buildId: super::MaybeMissing<crate::wire::WireText>, f_sourceMapUrl: super::MaybeMissing<crate::wire::WireText>, f_startLine: f64, f_startColumn: f64, f_endLine: f64, f_endColumn: f64, f_isModule: super::MaybeMissing<bool>, f_length: super::MaybeMissing<f64>)->Self{Self{f_scriptKey, f_url, f_hash, f_buildId, f_sourceMapUrl, f_startLine, f_startColumn, f_endLine, f_endColumn, f_isModule, f_length}}
    pub fn f_scriptKey(&self)->&crate::public_types::port_ids_3b62ccdb4536::T_RuntimeScriptKey{&self.f_scriptKey}
    pub fn f_url(&self)->&crate::wire::WireText{&self.f_url}
    pub fn f_hash(&self)->&crate::wire::WireText{&self.f_hash}
    pub fn f_buildId(&self)->&super::MaybeMissing<crate::wire::WireText>{&self.f_buildId}
    pub fn f_sourceMapUrl(&self)->&super::MaybeMissing<crate::wire::WireText>{&self.f_sourceMapUrl}
    pub fn f_startLine(&self)->&f64{&self.f_startLine}
    pub fn f_startColumn(&self)->&f64{&self.f_startColumn}
    pub fn f_endLine(&self)->&f64{&self.f_endLine}
    pub fn f_endColumn(&self)->&f64{&self.f_endColumn}
    pub fn f_isModule(&self)->&super::MaybeMissing<bool>{&self.f_isModule}
    pub fn f_length(&self)->&super::MaybeMissing<f64>{&self.f_length}
}
#[derive(Clone)] pub enum V_N_ClientScriptDescriptor_0 { Owned(N_ClientScriptDescriptor_0_Own), Source(crate::public_types::port_sources_c8b57851be57::T_RuntimeScript) }
#[derive(Clone)] pub struct N_ClientScriptDescriptor_0(V_N_ClientScriptDescriptor_0);
impl N_ClientScriptDescriptor_0 {
    pub fn new(f_scriptKey: crate::public_types::port_ids_3b62ccdb4536::T_RuntimeScriptKey, f_url: crate::wire::WireText, f_hash: crate::wire::WireText, f_buildId: super::MaybeMissing<crate::wire::WireText>, f_sourceMapUrl: super::MaybeMissing<crate::wire::WireText>, f_startLine: f64, f_startColumn: f64, f_endLine: f64, f_endColumn: f64, f_isModule: super::MaybeMissing<bool>, f_length: super::MaybeMissing<f64>)->Self{Self(V_N_ClientScriptDescriptor_0::Owned(N_ClientScriptDescriptor_0_Own::new(f_scriptKey, f_url, f_hash, f_buildId, f_sourceMapUrl, f_startLine, f_startColumn, f_endLine, f_endColumn, f_isModule, f_length)))}
    pub fn from_source(v:&crate::public_types::port_sources_c8b57851be57::T_RuntimeScript)->Self{Self(V_N_ClientScriptDescriptor_0::Source(v.clone()))}
    pub fn same_object(&self,other:&Self)->bool{match (&self.0,&other.0){(V_N_ClientScriptDescriptor_0::Owned(a),V_N_ClientScriptDescriptor_0::Owned(b))=>a.same_object(b),(V_N_ClientScriptDescriptor_0::Source(a),V_N_ClientScriptDescriptor_0::Source(b))=>a.same_object(b),_=>false}}
    pub fn f_scriptKey(&self)->crate::public_types::port_ids_3b62ccdb4536::T_RuntimeScriptKey{match &self.0{V_N_ClientScriptDescriptor_0::Owned(a)=>a.f_scriptKey(),V_N_ClientScriptDescriptor_0::Source(a)=>a.f_scriptKey()}}
    pub fn f_url(&self)->crate::wire::WireText{match &self.0{V_N_ClientScriptDescriptor_0::Owned(a)=>a.f_url(),V_N_ClientScriptDescriptor_0::Source(a)=>a.f_url()}}
    pub fn f_hash(&self)->crate::wire::WireText{match &self.0{V_N_ClientScriptDescriptor_0::Owned(a)=>a.f_hash(),V_N_ClientScriptDescriptor_0::Source(a)=>a.f_hash()}}
    pub fn f_buildId(&self)->super::MaybeMissing<crate::wire::WireText>{match &self.0{V_N_ClientScriptDescriptor_0::Owned(a)=>a.f_buildId(),V_N_ClientScriptDescriptor_0::Source(a)=>a.f_buildId()}}
    pub fn f_sourceMapUrl(&self)->super::MaybeMissing<crate::wire::WireText>{match &self.0{V_N_ClientScriptDescriptor_0::Owned(a)=>a.f_sourceMapUrl(),V_N_ClientScriptDescriptor_0::Source(a)=>a.f_sourceMapUrl()}}
    pub fn f_startLine(&self)->f64{match &self.0{V_N_ClientScriptDescriptor_0::Owned(a)=>a.f_startLine(),V_N_ClientScriptDescriptor_0::Source(a)=>a.f_startLine()}}
    pub fn f_startColumn(&self)->f64{match &self.0{V_N_ClientScriptDescriptor_0::Owned(a)=>a.f_startColumn(),V_N_ClientScriptDescriptor_0::Source(a)=>a.f_startColumn()}}
    pub fn f_endLine(&self)->f64{match &self.0{V_N_ClientScriptDescriptor_0::Owned(a)=>a.f_endLine(),V_N_ClientScriptDescriptor_0::Source(a)=>a.f_endLine()}}
    pub fn f_endColumn(&self)->f64{match &self.0{V_N_ClientScriptDescriptor_0::Owned(a)=>a.f_endColumn(),V_N_ClientScriptDescriptor_0::Source(a)=>a.f_endColumn()}}
    pub fn f_isModule(&self)->super::MaybeMissing<bool>{match &self.0{V_N_ClientScriptDescriptor_0::Owned(a)=>a.f_isModule(),V_N_ClientScriptDescriptor_0::Source(a)=>a.f_isModule()}}
    pub fn f_length(&self)->super::MaybeMissing<f64>{match &self.0{V_N_ClientScriptDescriptor_0::Owned(a)=>a.f_length(),V_N_ClientScriptDescriptor_0::Source(a)=>a.f_length()}}
}

pub type T_ClientScriptDescriptor = crate::public_types::port_commands_0a48e62c8f3e::N_ClientScriptDescriptor_0;

struct D_ClientSourceError {
    identity: std::rc::Rc<()>,
    f_code: crate::public_types::S_1a51210139a23a515a4ad6ba0266e861efa027a195918aa38963f42d02623c82,
    f_message: crate::wire::WireText,
}
#[derive(Clone)] pub struct T_ClientSourceError(std::rc::Rc<std::cell::RefCell<D_ClientSourceError>>);
impl T_ClientSourceError {
    pub fn new(f_code: crate::public_types::S_1a51210139a23a515a4ad6ba0266e861efa027a195918aa38963f42d02623c82, f_message: crate::wire::WireText)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_ClientSourceError{identity: std::rc::Rc::new(()), f_code, f_message})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_code(&self)->crate::public_types::S_1a51210139a23a515a4ad6ba0266e861efa027a195918aa38963f42d02623c82{self.0.borrow().f_code.clone()}
    pub fn f_message(&self)->crate::wire::WireText{self.0.borrow().f_message.clone()}
}
pub struct F_ClientSourceError {
    f_code: crate::public_types::S_1a51210139a23a515a4ad6ba0266e861efa027a195918aa38963f42d02623c82,
    f_message: crate::wire::WireText,
}
impl F_ClientSourceError {
    pub fn new(f_code: crate::public_types::S_1a51210139a23a515a4ad6ba0266e861efa027a195918aa38963f42d02623c82, f_message: crate::wire::WireText)->Self{Self{f_code, f_message}}
    pub fn f_code(&self)->&crate::public_types::S_1a51210139a23a515a4ad6ba0266e861efa027a195918aa38963f42d02623c82{&self.f_code}
    pub fn f_message(&self)->&crate::wire::WireText{&self.f_message}
}

struct B_N_ClientSourceCommand_1 {
    identity: std::rc::Rc<()>,
    f_op: crate::public_types::S_c4a65b1f215de805057e9b3bb65e8dc75731b346183deea7b1f3435a2f93574a,
}
#[derive(Clone)] pub struct N_ClientSourceCommand_1(std::rc::Rc<std::cell::RefCell<B_N_ClientSourceCommand_1>>);
impl N_ClientSourceCommand_1 {
    pub fn new(f_op: crate::public_types::S_c4a65b1f215de805057e9b3bb65e8dc75731b346183deea7b1f3435a2f93574a)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_ClientSourceCommand_1{identity: std::rc::Rc::new(()), f_op})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_op(&self)->crate::public_types::S_c4a65b1f215de805057e9b3bb65e8dc75731b346183deea7b1f3435a2f93574a{self.0.borrow().f_op.clone()}
}
pub struct Z_N_ClientSourceCommand_1 {
    f_op: crate::public_types::S_c4a65b1f215de805057e9b3bb65e8dc75731b346183deea7b1f3435a2f93574a,
}
impl Z_N_ClientSourceCommand_1 {
    pub fn new(f_op: crate::public_types::S_c4a65b1f215de805057e9b3bb65e8dc75731b346183deea7b1f3435a2f93574a)->Self{Self{f_op}}
    pub fn f_op(&self)->&crate::public_types::S_c4a65b1f215de805057e9b3bb65e8dc75731b346183deea7b1f3435a2f93574a{&self.f_op}
}

struct B_N_ClientSourceCommand_2 {
    identity: std::rc::Rc<()>,
    f_op: crate::public_types::S_5c0f4cfc9c66a37211c759c65d6095a9a572622ef64d8c30a08014f95b929989,
    f_scriptKey: crate::public_types::port_ids_3b62ccdb4536::T_RuntimeScriptKey,
    f_content: crate::contracts::port_commands_0a48e62c8f3e::T_ClientSourceContentKind,
    f_offset: f64,
    f_maxBytes: f64,
}
#[derive(Clone)] pub struct N_ClientSourceCommand_2(std::rc::Rc<std::cell::RefCell<B_N_ClientSourceCommand_2>>);
impl N_ClientSourceCommand_2 {
    pub fn new(f_op: crate::public_types::S_5c0f4cfc9c66a37211c759c65d6095a9a572622ef64d8c30a08014f95b929989, f_scriptKey: crate::public_types::port_ids_3b62ccdb4536::T_RuntimeScriptKey, f_content: crate::contracts::port_commands_0a48e62c8f3e::T_ClientSourceContentKind, f_offset: f64, f_maxBytes: f64)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_ClientSourceCommand_2{identity: std::rc::Rc::new(()), f_op, f_scriptKey, f_content, f_offset, f_maxBytes})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_op(&self)->crate::public_types::S_5c0f4cfc9c66a37211c759c65d6095a9a572622ef64d8c30a08014f95b929989{self.0.borrow().f_op.clone()}
    pub fn f_scriptKey(&self)->crate::public_types::port_ids_3b62ccdb4536::T_RuntimeScriptKey{self.0.borrow().f_scriptKey.clone()}
    pub fn f_content(&self)->crate::contracts::port_commands_0a48e62c8f3e::T_ClientSourceContentKind{self.0.borrow().f_content.clone()}
    pub fn f_offset(&self)->f64{self.0.borrow().f_offset.clone()}
    pub fn f_maxBytes(&self)->f64{self.0.borrow().f_maxBytes.clone()}
}
pub struct Z_N_ClientSourceCommand_2 {
    f_op: crate::public_types::S_5c0f4cfc9c66a37211c759c65d6095a9a572622ef64d8c30a08014f95b929989,
    f_scriptKey: crate::public_types::port_ids_3b62ccdb4536::T_RuntimeScriptKey,
    f_content: crate::contracts::port_commands_0a48e62c8f3e::T_ClientSourceContentKind,
    f_offset: f64,
    f_maxBytes: f64,
}
impl Z_N_ClientSourceCommand_2 {
    pub fn new(f_op: crate::public_types::S_5c0f4cfc9c66a37211c759c65d6095a9a572622ef64d8c30a08014f95b929989, f_scriptKey: crate::public_types::port_ids_3b62ccdb4536::T_RuntimeScriptKey, f_content: crate::contracts::port_commands_0a48e62c8f3e::T_ClientSourceContentKind, f_offset: f64, f_maxBytes: f64)->Self{Self{f_op, f_scriptKey, f_content, f_offset, f_maxBytes}}
    pub fn f_op(&self)->&crate::public_types::S_5c0f4cfc9c66a37211c759c65d6095a9a572622ef64d8c30a08014f95b929989{&self.f_op}
    pub fn f_scriptKey(&self)->&crate::public_types::port_ids_3b62ccdb4536::T_RuntimeScriptKey{&self.f_scriptKey}
    pub fn f_content(&self)->&crate::contracts::port_commands_0a48e62c8f3e::T_ClientSourceContentKind{&self.f_content}
    pub fn f_offset(&self)->&f64{&self.f_offset}
    pub fn f_maxBytes(&self)->&f64{&self.f_maxBytes}
}

#[derive(Clone)] pub enum U_ClientSourceCommand_0 { V0(crate::public_types::port_commands_0a48e62c8f3e::N_ClientSourceCommand_1), V1(crate::public_types::port_commands_0a48e62c8f3e::N_ClientSourceCommand_2) }

pub enum R_U_ClientSourceCommand_0 { V0(super::Snapshot<crate::public_types::port_commands_0a48e62c8f3e::Z_N_ClientSourceCommand_1>), V1(super::Snapshot<crate::public_types::port_commands_0a48e62c8f3e::Z_N_ClientSourceCommand_2>) }

pub type T_ClientSourceCommand = crate::public_types::port_commands_0a48e62c8f3e::U_ClientSourceCommand_0;

pub use crate::contracts::port_commands_0a48e62c8f3e::T_ClientSourceContentKind as T_ClientSourceContentKind;


#![allow(non_snake_case,non_camel_case_types,dead_code)]

#[derive(Clone)] pub enum U_WorkerSpawnOptions_0 { V0(crate::public_types::S_3f409d4f11de145c412a50a718009df79ff885a07bfe4f2fa701ddf33b2c9165), V1(crate::public_types::S_1985b88c83d9bfb64df06a3e055d6a028573902da180fc2033d11c8508ea42f7), V2(crate::public_types::S_7968a63ae22a34e1b7accaba86736bce1bbf20e6fd8c66706aa39ec630695f61), V3(super::ReadonlyArray<crate::public_types::port_child_process_247f54895f58::T_StdioSetting>) }

pub enum R_U_WorkerSpawnOptions_0 { V0(crate::public_types::S_3f409d4f11de145c412a50a718009df79ff885a07bfe4f2fa701ddf33b2c9165), V1(crate::public_types::S_1985b88c83d9bfb64df06a3e055d6a028573902da180fc2033d11c8508ea42f7), V2(crate::public_types::S_7968a63ae22a34e1b7accaba86736bce1bbf20e6fd8c66706aa39ec630695f61), V3(super::FrozenArray<crate::public_types::port_child_process_247f54895f58::T_StdioSetting>) }

struct D_WorkerSpawnOptions {
    identity: std::rc::Rc<()>,
    f_cwd: super::MaybeMissing<super::MaybeUndefined<crate::wire::WireText>>,
    f_env: super::MaybeMissing<super::MaybeUndefined<super::Dictionary<super::MaybeUndefined<crate::wire::WireText>>>>,
    f_stdio: super::MaybeMissing<super::MaybeUndefined<crate::public_types::port_child_process_247f54895f58::U_WorkerSpawnOptions_0>>,
    f_detached: super::MaybeMissing<super::MaybeUndefined<bool>>,
}
#[derive(Clone)] pub struct T_WorkerSpawnOptions(std::rc::Rc<std::cell::RefCell<D_WorkerSpawnOptions>>);
impl T_WorkerSpawnOptions {
    pub fn new(f_cwd: super::MaybeMissing<super::MaybeUndefined<crate::wire::WireText>>, f_env: super::MaybeMissing<super::MaybeUndefined<super::Dictionary<super::MaybeUndefined<crate::wire::WireText>>>>, f_stdio: super::MaybeMissing<super::MaybeUndefined<crate::public_types::port_child_process_247f54895f58::U_WorkerSpawnOptions_0>>, f_detached: super::MaybeMissing<super::MaybeUndefined<bool>>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_WorkerSpawnOptions{identity: std::rc::Rc::new(()), f_cwd, f_env, f_stdio, f_detached})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_cwd(&self)->super::MaybeMissing<super::MaybeUndefined<crate::wire::WireText>>{self.0.borrow().f_cwd.clone()}
    pub fn set_f_cwd(&self,value:super::MaybeMissing<super::MaybeUndefined<crate::wire::WireText>>){self.0.borrow_mut().f_cwd=value;}
    pub fn f_env(&self)->super::MaybeMissing<super::MaybeUndefined<super::Dictionary<super::MaybeUndefined<crate::wire::WireText>>>>{self.0.borrow().f_env.clone()}
    pub fn set_f_env(&self,value:super::MaybeMissing<super::MaybeUndefined<super::Dictionary<super::MaybeUndefined<crate::wire::WireText>>>>){self.0.borrow_mut().f_env=value;}
    pub fn f_stdio(&self)->super::MaybeMissing<super::MaybeUndefined<crate::public_types::port_child_process_247f54895f58::U_WorkerSpawnOptions_0>>{self.0.borrow().f_stdio.clone()}
    pub fn set_f_stdio(&self,value:super::MaybeMissing<super::MaybeUndefined<crate::public_types::port_child_process_247f54895f58::U_WorkerSpawnOptions_0>>){self.0.borrow_mut().f_stdio=value;}
    pub fn f_detached(&self)->super::MaybeMissing<super::MaybeUndefined<bool>>{self.0.borrow().f_detached.clone()}
    pub fn set_f_detached(&self,value:super::MaybeMissing<super::MaybeUndefined<bool>>){self.0.borrow_mut().f_detached=value;}
}

pub type T_StdioSetting = crate::public_types::S_66211fa825310d0fe5c37d38ba276f5e4113309182273673df01cb2528faef9d;


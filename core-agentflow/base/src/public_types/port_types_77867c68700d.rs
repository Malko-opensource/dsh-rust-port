#![allow(non_snake_case,non_camel_case_types,dead_code)]

pub struct A_CliAccountText<P_0: super::StringValue>(std::marker::PhantomData<fn()->(P_0,)>);
pub trait Y_CliAccountText { type Output; }
impl<P_0: super::StringValue> Y_CliAccountText for A_CliAccountText<P_0> {type Output=super::NativeCallable<super::Unknown, (P_0,), super::OptionalArgument<super::MaybeUndefined<super::ReadonlyDictionary<crate::wire::WireText>>, Vec<super::Unknown>>, crate::public_types::port_types_7f323fe93dec::T_LocalizedText>;}
pub type T_CliAccountText<P_0> = <A_CliAccountText<P_0> as Y_CliAccountText>::Output;

pub type G_e71857ffe3bcdb8e5f89f6fb425823968a2fadd6807d4615dc23de01558cbda2 = crate::public_types::port_types_822f756e8f6c::G_3b379d6b8f7787344f939993f140f2f512dc671132789c7eea49f686891465b9;

struct B_G_c1991b9271b427039a26fb895ee1728f77e0c2798df92839f3980fc6be94e1db {
    identity: std::rc::Rc<()>,
    f_command: crate::contracts::port_types_d5014f957f21::T_DingtalkCommand,
    f_exitCode: super::Nullable<f64>,
}
#[derive(Clone)] pub struct G_c1991b9271b427039a26fb895ee1728f77e0c2798df92839f3980fc6be94e1db(std::rc::Rc<std::cell::RefCell<B_G_c1991b9271b427039a26fb895ee1728f77e0c2798df92839f3980fc6be94e1db>>);
impl G_c1991b9271b427039a26fb895ee1728f77e0c2798df92839f3980fc6be94e1db {
    pub fn new(f_command: crate::contracts::port_types_d5014f957f21::T_DingtalkCommand, f_exitCode: super::Nullable<f64>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_G_c1991b9271b427039a26fb895ee1728f77e0c2798df92839f3980fc6be94e1db{identity: std::rc::Rc::new(()), f_command, f_exitCode})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_command(&self)->crate::contracts::port_types_d5014f957f21::T_DingtalkCommand{self.0.borrow().f_command.clone()}
    pub fn f_exitCode(&self)->super::Nullable<f64>{self.0.borrow().f_exitCode.clone()}
}
pub struct Z_G_c1991b9271b427039a26fb895ee1728f77e0c2798df92839f3980fc6be94e1db {
    f_command: crate::contracts::port_types_d5014f957f21::T_DingtalkCommand,
    f_exitCode: super::Nullable<f64>,
}
impl Z_G_c1991b9271b427039a26fb895ee1728f77e0c2798df92839f3980fc6be94e1db {
    pub fn new(f_command: crate::contracts::port_types_d5014f957f21::T_DingtalkCommand, f_exitCode: super::Nullable<f64>)->Self{Self{f_command, f_exitCode}}
    pub fn f_command(&self)->&crate::contracts::port_types_d5014f957f21::T_DingtalkCommand{&self.f_command}
    pub fn f_exitCode(&self)->&super::Nullable<f64>{&self.f_exitCode}
}

pub type G_21795d946547ee2cee13694269d393d956178519c9880fd707241b8dc2d35d3e = crate::public_types::port_types_822f756e8f6c::G_a08958ec1659c222ad515f1aa2fd02aa4024b9fa6607097b04b00124cec98234;

struct B_G_04b484299d5e5ef05cef6dbf006d5d943c7f8b266facace8190c71d3e224de9a {
    identity: std::rc::Rc<()>,
    f_command: crate::contracts::port_types_3164ad5b6472::T_FeishuCommand,
    f_exitCode: super::Nullable<f64>,
}
#[derive(Clone)] pub struct G_04b484299d5e5ef05cef6dbf006d5d943c7f8b266facace8190c71d3e224de9a(std::rc::Rc<std::cell::RefCell<B_G_04b484299d5e5ef05cef6dbf006d5d943c7f8b266facace8190c71d3e224de9a>>);
impl G_04b484299d5e5ef05cef6dbf006d5d943c7f8b266facace8190c71d3e224de9a {
    pub fn new(f_command: crate::contracts::port_types_3164ad5b6472::T_FeishuCommand, f_exitCode: super::Nullable<f64>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_G_04b484299d5e5ef05cef6dbf006d5d943c7f8b266facace8190c71d3e224de9a{identity: std::rc::Rc::new(()), f_command, f_exitCode})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_command(&self)->crate::contracts::port_types_3164ad5b6472::T_FeishuCommand{self.0.borrow().f_command.clone()}
    pub fn f_exitCode(&self)->super::Nullable<f64>{self.0.borrow().f_exitCode.clone()}
}
pub struct Z_G_04b484299d5e5ef05cef6dbf006d5d943c7f8b266facace8190c71d3e224de9a {
    f_command: crate::contracts::port_types_3164ad5b6472::T_FeishuCommand,
    f_exitCode: super::Nullable<f64>,
}
impl Z_G_04b484299d5e5ef05cef6dbf006d5d943c7f8b266facace8190c71d3e224de9a {
    pub fn new(f_command: crate::contracts::port_types_3164ad5b6472::T_FeishuCommand, f_exitCode: super::Nullable<f64>)->Self{Self{f_command, f_exitCode}}
    pub fn f_command(&self)->&crate::contracts::port_types_3164ad5b6472::T_FeishuCommand{&self.f_command}
    pub fn f_exitCode(&self)->&super::Nullable<f64>{&self.f_exitCode}
}

pub type G_2c32de3feceecad8cf8aa1d9623ea7429ee498d5be48a1dffcbab4f1987fb75e = crate::public_types::port_types_822f756e8f6c::G_2e01ff3d831d57f613a895498cec596214deb9bcb5545841e0c7c3014388a16f;

struct B_G_5c30498f46b55e4c273a63a86ed9aa3b742ca1e9f3cb3b7f1dfbadf8dc709731 {
    identity: std::rc::Rc<()>,
    f_command: crate::contracts::port_types_d9cc9e3bc522::T_TencentMeetingCommand,
    f_exitCode: super::Nullable<f64>,
}
#[derive(Clone)] pub struct G_5c30498f46b55e4c273a63a86ed9aa3b742ca1e9f3cb3b7f1dfbadf8dc709731(std::rc::Rc<std::cell::RefCell<B_G_5c30498f46b55e4c273a63a86ed9aa3b742ca1e9f3cb3b7f1dfbadf8dc709731>>);
impl G_5c30498f46b55e4c273a63a86ed9aa3b742ca1e9f3cb3b7f1dfbadf8dc709731 {
    pub fn new(f_command: crate::contracts::port_types_d9cc9e3bc522::T_TencentMeetingCommand, f_exitCode: super::Nullable<f64>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_G_5c30498f46b55e4c273a63a86ed9aa3b742ca1e9f3cb3b7f1dfbadf8dc709731{identity: std::rc::Rc::new(()), f_command, f_exitCode})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_command(&self)->crate::contracts::port_types_d9cc9e3bc522::T_TencentMeetingCommand{self.0.borrow().f_command.clone()}
    pub fn f_exitCode(&self)->super::Nullable<f64>{self.0.borrow().f_exitCode.clone()}
}
pub struct Z_G_5c30498f46b55e4c273a63a86ed9aa3b742ca1e9f3cb3b7f1dfbadf8dc709731 {
    f_command: crate::contracts::port_types_d9cc9e3bc522::T_TencentMeetingCommand,
    f_exitCode: super::Nullable<f64>,
}
impl Z_G_5c30498f46b55e4c273a63a86ed9aa3b742ca1e9f3cb3b7f1dfbadf8dc709731 {
    pub fn new(f_command: crate::contracts::port_types_d9cc9e3bc522::T_TencentMeetingCommand, f_exitCode: super::Nullable<f64>)->Self{Self{f_command, f_exitCode}}
    pub fn f_command(&self)->&crate::contracts::port_types_d9cc9e3bc522::T_TencentMeetingCommand{&self.f_command}
    pub fn f_exitCode(&self)->&super::Nullable<f64>{&self.f_exitCode}
}

pub type G_e90e3cf676ed7f63406360b39b17d304094a5bdfd36890e20224eaba239bdc3f = crate::public_types::port_types_822f756e8f6c::G_6db15b25f3fd63352905325c75eea2561de4022ed1246f27428f4f30bd0c6f36;

struct B_G_37278e6aa3aaa25b354642e7225424517ac9e5c9fdfe1fb9222fbfca04c16377 {
    identity: std::rc::Rc<()>,
    f_command: crate::contracts::port_types_9fe1b17f69a1::T_WecomCommand,
    f_exitCode: super::Nullable<f64>,
}
#[derive(Clone)] pub struct G_37278e6aa3aaa25b354642e7225424517ac9e5c9fdfe1fb9222fbfca04c16377(std::rc::Rc<std::cell::RefCell<B_G_37278e6aa3aaa25b354642e7225424517ac9e5c9fdfe1fb9222fbfca04c16377>>);
impl G_37278e6aa3aaa25b354642e7225424517ac9e5c9fdfe1fb9222fbfca04c16377 {
    pub fn new(f_command: crate::contracts::port_types_9fe1b17f69a1::T_WecomCommand, f_exitCode: super::Nullable<f64>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_G_37278e6aa3aaa25b354642e7225424517ac9e5c9fdfe1fb9222fbfca04c16377{identity: std::rc::Rc::new(()), f_command, f_exitCode})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_command(&self)->crate::contracts::port_types_9fe1b17f69a1::T_WecomCommand{self.0.borrow().f_command.clone()}
    pub fn f_exitCode(&self)->super::Nullable<f64>{self.0.borrow().f_exitCode.clone()}
}
pub struct Z_G_37278e6aa3aaa25b354642e7225424517ac9e5c9fdfe1fb9222fbfca04c16377 {
    f_command: crate::contracts::port_types_9fe1b17f69a1::T_WecomCommand,
    f_exitCode: super::Nullable<f64>,
}
impl Z_G_37278e6aa3aaa25b354642e7225424517ac9e5c9fdfe1fb9222fbfca04c16377 {
    pub fn new(f_command: crate::contracts::port_types_9fe1b17f69a1::T_WecomCommand, f_exitCode: super::Nullable<f64>)->Self{Self{f_command, f_exitCode}}
    pub fn f_command(&self)->&crate::contracts::port_types_9fe1b17f69a1::T_WecomCommand{&self.f_command}
    pub fn f_exitCode(&self)->&super::Nullable<f64>{&self.f_exitCode}
}


#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_FilesystemCallFrame {
    identity: std::rc::Rc<()>,
    f_t: crate::public_types::S_6eb0524a2f5bf287eb5a60e88cad79f476ac7ca613fc97f58fd9ae77327fc875,
    f_id: f64,
    f_op: crate::contracts::port_protocol_39a4072dfc76::T_FilesystemOperation,
    f_args: super::ReadonlyArray<super::Unknown>,
}
#[derive(Clone)] pub struct T_FilesystemCallFrame(std::rc::Rc<std::cell::RefCell<D_FilesystemCallFrame>>);
impl T_FilesystemCallFrame {
    pub fn new(f_t: crate::public_types::S_6eb0524a2f5bf287eb5a60e88cad79f476ac7ca613fc97f58fd9ae77327fc875, f_id: f64, f_op: crate::contracts::port_protocol_39a4072dfc76::T_FilesystemOperation, f_args: super::ReadonlyArray<super::Unknown>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_FilesystemCallFrame{identity: std::rc::Rc::new(()), f_t, f_id, f_op, f_args})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_t(&self)->crate::public_types::S_6eb0524a2f5bf287eb5a60e88cad79f476ac7ca613fc97f58fd9ae77327fc875{self.0.borrow().f_t.clone()}
    pub fn set_f_t(&self,value:crate::public_types::S_6eb0524a2f5bf287eb5a60e88cad79f476ac7ca613fc97f58fd9ae77327fc875){self.0.borrow_mut().f_t=value;}
    pub fn f_id(&self)->f64{self.0.borrow().f_id.clone()}
    pub fn set_f_id(&self,value:f64){self.0.borrow_mut().f_id=value;}
    pub fn f_op(&self)->crate::contracts::port_protocol_39a4072dfc76::T_FilesystemOperation{self.0.borrow().f_op.clone()}
    pub fn set_f_op(&self,value:crate::contracts::port_protocol_39a4072dfc76::T_FilesystemOperation){self.0.borrow_mut().f_op=value;}
    pub fn f_args(&self)->super::ReadonlyArray<super::Unknown>{self.0.borrow().f_args.clone()}
    pub fn set_f_args(&self,value:super::ReadonlyArray<super::Unknown>){self.0.borrow_mut().f_args=value;}
}

struct B_N_FilesystemReplyFrame_0 {
    identity: std::rc::Rc<()>,
    f_code: super::MaybeMissing<super::MaybeUndefined<crate::wire::WireText>>,
    f_message: crate::wire::WireText,
}
#[derive(Clone)] pub struct N_FilesystemReplyFrame_0(std::rc::Rc<std::cell::RefCell<B_N_FilesystemReplyFrame_0>>);
impl N_FilesystemReplyFrame_0 {
    pub fn new(f_code: super::MaybeMissing<super::MaybeUndefined<crate::wire::WireText>>, f_message: crate::wire::WireText)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_FilesystemReplyFrame_0{identity: std::rc::Rc::new(()), f_code, f_message})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_code(&self)->super::MaybeMissing<super::MaybeUndefined<crate::wire::WireText>>{self.0.borrow().f_code.clone()}
    pub fn set_f_code(&self,value:super::MaybeMissing<super::MaybeUndefined<crate::wire::WireText>>){self.0.borrow_mut().f_code=value;}
    pub fn f_message(&self)->crate::wire::WireText{self.0.borrow().f_message.clone()}
    pub fn set_f_message(&self,value:crate::wire::WireText){self.0.borrow_mut().f_message=value;}
}
pub struct Z_N_FilesystemReplyFrame_0 {
    f_code: super::MaybeMissing<super::MaybeUndefined<crate::wire::WireText>>,
    f_message: crate::wire::WireText,
}
impl Z_N_FilesystemReplyFrame_0 {
    pub fn new(f_code: super::MaybeMissing<super::MaybeUndefined<crate::wire::WireText>>, f_message: crate::wire::WireText)->Self{Self{f_code, f_message}}
    pub fn f_code(&self)->&super::MaybeMissing<super::MaybeUndefined<crate::wire::WireText>>{&self.f_code}
    pub fn f_message(&self)->&crate::wire::WireText{&self.f_message}
}

struct D_FilesystemReplyFrame {
    identity: std::rc::Rc<()>,
    f_t: crate::public_types::S_87b5bf3d07683591a2a59339e526d7a2b47251983962809755a57e42511b20c7,
    f_id: f64,
    f_value: super::MaybeMissing<super::Unknown>,
    f_failure: super::MaybeMissing<crate::public_types::port_protocol_39a4072dfc76::N_FilesystemReplyFrame_0>,
}
#[derive(Clone)] pub struct T_FilesystemReplyFrame(std::rc::Rc<std::cell::RefCell<D_FilesystemReplyFrame>>);
impl T_FilesystemReplyFrame {
    pub fn new(f_t: crate::public_types::S_87b5bf3d07683591a2a59339e526d7a2b47251983962809755a57e42511b20c7, f_id: f64, f_value: super::MaybeMissing<super::Unknown>, f_failure: super::MaybeMissing<crate::public_types::port_protocol_39a4072dfc76::N_FilesystemReplyFrame_0>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_FilesystemReplyFrame{identity: std::rc::Rc::new(()), f_t, f_id, f_value, f_failure})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_t(&self)->crate::public_types::S_87b5bf3d07683591a2a59339e526d7a2b47251983962809755a57e42511b20c7{self.0.borrow().f_t.clone()}
    pub fn set_f_t(&self,value:crate::public_types::S_87b5bf3d07683591a2a59339e526d7a2b47251983962809755a57e42511b20c7){self.0.borrow_mut().f_t=value;}
    pub fn f_id(&self)->f64{self.0.borrow().f_id.clone()}
    pub fn set_f_id(&self,value:f64){self.0.borrow_mut().f_id=value;}
    pub fn f_value(&self)->super::MaybeMissing<super::Unknown>{self.0.borrow().f_value.clone()}
    pub fn set_f_value(&self,value:super::MaybeMissing<super::Unknown>){self.0.borrow_mut().f_value=value;}
    pub fn f_failure(&self)->super::MaybeMissing<crate::public_types::port_protocol_39a4072dfc76::N_FilesystemReplyFrame_0>{self.0.borrow().f_failure.clone()}
    pub fn set_f_failure(&self,value:super::MaybeMissing<crate::public_types::port_protocol_39a4072dfc76::N_FilesystemReplyFrame_0>){self.0.borrow_mut().f_failure=value;}
}

#[derive(Clone)] pub enum U_ToProcessFrame_0 { V0(crate::public_types::port_protocol_39a4072dfc76::T_ShellStartFrame), V1(crate::public_types::port_protocol_39a4072dfc76::T_ShellSignalFrame), V2(crate::public_types::port_protocol_39a4072dfc76::T_FilesystemReplyFrame) }

pub type T_ToProcessFrame = crate::public_types::port_protocol_39a4072dfc76::U_ToProcessFrame_0;

struct D_ShellStartFrame {
    identity: std::rc::Rc<()>,
    f_t: crate::public_types::S_5e6d51ab4dead333d01de74a8cdeb6aa697900ed5081ff3e347062fd18cc96af,
    f_script: super::MaybeMissing<super::MaybeUndefined<crate::wire::WireText>>,
    f_argv: super::ReadonlyArray<crate::wire::WireText>,
    f_cwd: crate::wire::WireText,
    f_env: super::Dictionary<crate::wire::WireText>,
    f_stdin: crate::wire::WireText,
}
#[derive(Clone)] pub struct T_ShellStartFrame(std::rc::Rc<std::cell::RefCell<D_ShellStartFrame>>);
impl T_ShellStartFrame {
    pub fn new(f_t: crate::public_types::S_5e6d51ab4dead333d01de74a8cdeb6aa697900ed5081ff3e347062fd18cc96af, f_script: super::MaybeMissing<super::MaybeUndefined<crate::wire::WireText>>, f_argv: super::ReadonlyArray<crate::wire::WireText>, f_cwd: crate::wire::WireText, f_env: super::Dictionary<crate::wire::WireText>, f_stdin: crate::wire::WireText)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_ShellStartFrame{identity: std::rc::Rc::new(()), f_t, f_script, f_argv, f_cwd, f_env, f_stdin})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_t(&self)->crate::public_types::S_5e6d51ab4dead333d01de74a8cdeb6aa697900ed5081ff3e347062fd18cc96af{self.0.borrow().f_t.clone()}
    pub fn set_f_t(&self,value:crate::public_types::S_5e6d51ab4dead333d01de74a8cdeb6aa697900ed5081ff3e347062fd18cc96af){self.0.borrow_mut().f_t=value;}
    pub fn f_script(&self)->super::MaybeMissing<super::MaybeUndefined<crate::wire::WireText>>{self.0.borrow().f_script.clone()}
    pub fn set_f_script(&self,value:super::MaybeMissing<super::MaybeUndefined<crate::wire::WireText>>){self.0.borrow_mut().f_script=value;}
    pub fn f_argv(&self)->super::ReadonlyArray<crate::wire::WireText>{self.0.borrow().f_argv.clone()}
    pub fn set_f_argv(&self,value:super::ReadonlyArray<crate::wire::WireText>){self.0.borrow_mut().f_argv=value;}
    pub fn f_cwd(&self)->crate::wire::WireText{self.0.borrow().f_cwd.clone()}
    pub fn set_f_cwd(&self,value:crate::wire::WireText){self.0.borrow_mut().f_cwd=value;}
    pub fn f_env(&self)->super::Dictionary<crate::wire::WireText>{self.0.borrow().f_env.clone()}
    pub fn set_f_env(&self,value:super::Dictionary<crate::wire::WireText>){self.0.borrow_mut().f_env=value;}
    pub fn f_stdin(&self)->crate::wire::WireText{self.0.borrow().f_stdin.clone()}
    pub fn set_f_stdin(&self,value:crate::wire::WireText){self.0.borrow_mut().f_stdin=value;}
}

struct D_ShellSignalFrame {
    identity: std::rc::Rc<()>,
    f_t: crate::public_types::S_28f4e6c3bf14f62507edc84f200b27d90ce58d07ad0caf7f9db4a7979a02f678,
}
#[derive(Clone)] pub struct T_ShellSignalFrame(std::rc::Rc<std::cell::RefCell<D_ShellSignalFrame>>);
impl T_ShellSignalFrame {
    pub fn new(f_t: crate::public_types::S_28f4e6c3bf14f62507edc84f200b27d90ce58d07ad0caf7f9db4a7979a02f678)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_ShellSignalFrame{identity: std::rc::Rc::new(()), f_t})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_t(&self)->crate::public_types::S_28f4e6c3bf14f62507edc84f200b27d90ce58d07ad0caf7f9db4a7979a02f678{self.0.borrow().f_t.clone()}
    pub fn set_f_t(&self,value:crate::public_types::S_28f4e6c3bf14f62507edc84f200b27d90ce58d07ad0caf7f9db4a7979a02f678){self.0.borrow_mut().f_t=value;}
}
pub struct F_ShellSignalFrame {
    f_t: crate::public_types::S_28f4e6c3bf14f62507edc84f200b27d90ce58d07ad0caf7f9db4a7979a02f678,
}
impl F_ShellSignalFrame {
    pub fn new(f_t: crate::public_types::S_28f4e6c3bf14f62507edc84f200b27d90ce58d07ad0caf7f9db4a7979a02f678)->Self{Self{f_t}}
    pub fn f_t(&self)->&crate::public_types::S_28f4e6c3bf14f62507edc84f200b27d90ce58d07ad0caf7f9db4a7979a02f678{&self.f_t}
}

#[derive(Clone)] pub enum U_FromProcessFrame_0 { V0(crate::public_types::port_protocol_39a4072dfc76::T_ShellOutputFrame), V1(crate::public_types::port_protocol_39a4072dfc76::T_ShellExitFrame), V2(crate::public_types::port_protocol_39a4072dfc76::T_FilesystemCallFrame) }

pub type T_FromProcessFrame = crate::public_types::port_protocol_39a4072dfc76::U_FromProcessFrame_0;

struct D_ShellOutputFrame {
    identity: std::rc::Rc<()>,
    f_t: crate::public_types::S_3d65797516aae4fa4b6bd897fae855fe57f2daee02cebe8f5b4f09f05e4a7269,
    f_stream: crate::public_types::S_df299fb9369b877a89a3271add35467eee681786abbf01db3056a9b9d2f25b3d,
    f_text: crate::wire::WireText,
}
#[derive(Clone)] pub struct T_ShellOutputFrame(std::rc::Rc<std::cell::RefCell<D_ShellOutputFrame>>);
impl T_ShellOutputFrame {
    pub fn new(f_t: crate::public_types::S_3d65797516aae4fa4b6bd897fae855fe57f2daee02cebe8f5b4f09f05e4a7269, f_stream: crate::public_types::S_df299fb9369b877a89a3271add35467eee681786abbf01db3056a9b9d2f25b3d, f_text: crate::wire::WireText)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_ShellOutputFrame{identity: std::rc::Rc::new(()), f_t, f_stream, f_text})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_t(&self)->crate::public_types::S_3d65797516aae4fa4b6bd897fae855fe57f2daee02cebe8f5b4f09f05e4a7269{self.0.borrow().f_t.clone()}
    pub fn set_f_t(&self,value:crate::public_types::S_3d65797516aae4fa4b6bd897fae855fe57f2daee02cebe8f5b4f09f05e4a7269){self.0.borrow_mut().f_t=value;}
    pub fn f_stream(&self)->crate::public_types::S_df299fb9369b877a89a3271add35467eee681786abbf01db3056a9b9d2f25b3d{self.0.borrow().f_stream.clone()}
    pub fn set_f_stream(&self,value:crate::public_types::S_df299fb9369b877a89a3271add35467eee681786abbf01db3056a9b9d2f25b3d){self.0.borrow_mut().f_stream=value;}
    pub fn f_text(&self)->crate::wire::WireText{self.0.borrow().f_text.clone()}
    pub fn set_f_text(&self,value:crate::wire::WireText){self.0.borrow_mut().f_text=value;}
}
pub struct F_ShellOutputFrame {
    f_t: crate::public_types::S_3d65797516aae4fa4b6bd897fae855fe57f2daee02cebe8f5b4f09f05e4a7269,
    f_stream: crate::public_types::S_df299fb9369b877a89a3271add35467eee681786abbf01db3056a9b9d2f25b3d,
    f_text: crate::wire::WireText,
}
impl F_ShellOutputFrame {
    pub fn new(f_t: crate::public_types::S_3d65797516aae4fa4b6bd897fae855fe57f2daee02cebe8f5b4f09f05e4a7269, f_stream: crate::public_types::S_df299fb9369b877a89a3271add35467eee681786abbf01db3056a9b9d2f25b3d, f_text: crate::wire::WireText)->Self{Self{f_t, f_stream, f_text}}
    pub fn f_t(&self)->&crate::public_types::S_3d65797516aae4fa4b6bd897fae855fe57f2daee02cebe8f5b4f09f05e4a7269{&self.f_t}
    pub fn f_stream(&self)->&crate::public_types::S_df299fb9369b877a89a3271add35467eee681786abbf01db3056a9b9d2f25b3d{&self.f_stream}
    pub fn f_text(&self)->&crate::wire::WireText{&self.f_text}
}

struct D_ShellExitFrame {
    identity: std::rc::Rc<()>,
    f_t: crate::public_types::S_87cd3b094b03e54b1c12f24436de69e4bca2ecd57a7fb7efab2d314da3225082,
    f_code: f64,
}
#[derive(Clone)] pub struct T_ShellExitFrame(std::rc::Rc<std::cell::RefCell<D_ShellExitFrame>>);
impl T_ShellExitFrame {
    pub fn new(f_t: crate::public_types::S_87cd3b094b03e54b1c12f24436de69e4bca2ecd57a7fb7efab2d314da3225082, f_code: f64)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_ShellExitFrame{identity: std::rc::Rc::new(()), f_t, f_code})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_t(&self)->crate::public_types::S_87cd3b094b03e54b1c12f24436de69e4bca2ecd57a7fb7efab2d314da3225082{self.0.borrow().f_t.clone()}
    pub fn set_f_t(&self,value:crate::public_types::S_87cd3b094b03e54b1c12f24436de69e4bca2ecd57a7fb7efab2d314da3225082){self.0.borrow_mut().f_t=value;}
    pub fn f_code(&self)->f64{self.0.borrow().f_code.clone()}
    pub fn set_f_code(&self,value:f64){self.0.borrow_mut().f_code=value;}
}
pub struct F_ShellExitFrame {
    f_t: crate::public_types::S_87cd3b094b03e54b1c12f24436de69e4bca2ecd57a7fb7efab2d314da3225082,
    f_code: f64,
}
impl F_ShellExitFrame {
    pub fn new(f_t: crate::public_types::S_87cd3b094b03e54b1c12f24436de69e4bca2ecd57a7fb7efab2d314da3225082, f_code: f64)->Self{Self{f_t, f_code}}
    pub fn f_t(&self)->&crate::public_types::S_87cd3b094b03e54b1c12f24436de69e4bca2ecd57a7fb7efab2d314da3225082{&self.f_t}
    pub fn f_code(&self)->&f64{&self.f_code}
}


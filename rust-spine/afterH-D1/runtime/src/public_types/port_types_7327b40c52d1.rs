#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_PluginsEventBaseline {
    identity: std::rc::Rc<()>,
    f_type: crate::public_types::S_ac9fdb54b49398e40c5486382a85c4e55ea656e234555249e2f968b4d877d904,
    f_graph: crate::public_types::port_manifest_5b0b22d74ad6::T_WebBootGraph,
}
#[derive(Clone)] pub struct T_PluginsEventBaseline(std::rc::Rc<std::cell::RefCell<D_PluginsEventBaseline>>);
impl T_PluginsEventBaseline {
    pub fn new(f_type: crate::public_types::S_ac9fdb54b49398e40c5486382a85c4e55ea656e234555249e2f968b4d877d904, f_graph: crate::public_types::port_manifest_5b0b22d74ad6::T_WebBootGraph)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_PluginsEventBaseline{identity: std::rc::Rc::new(()), f_type, f_graph})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_type(&self)->crate::public_types::S_ac9fdb54b49398e40c5486382a85c4e55ea656e234555249e2f968b4d877d904{self.0.borrow().f_type.clone()}
    pub fn set_f_type(&self,value:crate::public_types::S_ac9fdb54b49398e40c5486382a85c4e55ea656e234555249e2f968b4d877d904){self.0.borrow_mut().f_type=value;}
    pub fn f_graph(&self)->crate::public_types::port_manifest_5b0b22d74ad6::T_WebBootGraph{self.0.borrow().f_graph.clone()}
    pub fn set_f_graph(&self,value:crate::public_types::port_manifest_5b0b22d74ad6::T_WebBootGraph){self.0.borrow_mut().f_graph=value;}
}

struct B_N_PluginsEventIncrement_1 {
    identity: std::rc::Rc<()>,
    f_type: crate::public_types::S_09249cdcf298d0a82544479d25b03416802842ba939e227ac3b17c3085b87855,
    f_graph: crate::public_types::port_manifest_5b0b22d74ad6::T_WebBootGraph,
}
#[derive(Clone)] pub struct N_PluginsEventIncrement_1(std::rc::Rc<std::cell::RefCell<B_N_PluginsEventIncrement_1>>);
impl N_PluginsEventIncrement_1 {
    pub fn new(f_type: crate::public_types::S_09249cdcf298d0a82544479d25b03416802842ba939e227ac3b17c3085b87855, f_graph: crate::public_types::port_manifest_5b0b22d74ad6::T_WebBootGraph)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_PluginsEventIncrement_1{identity: std::rc::Rc::new(()), f_type, f_graph})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_type(&self)->crate::public_types::S_09249cdcf298d0a82544479d25b03416802842ba939e227ac3b17c3085b87855{self.0.borrow().f_type.clone()}
    pub fn set_f_type(&self,value:crate::public_types::S_09249cdcf298d0a82544479d25b03416802842ba939e227ac3b17c3085b87855){self.0.borrow_mut().f_type=value;}
    pub fn f_graph(&self)->crate::public_types::port_manifest_5b0b22d74ad6::T_WebBootGraph{self.0.borrow().f_graph.clone()}
    pub fn set_f_graph(&self,value:crate::public_types::port_manifest_5b0b22d74ad6::T_WebBootGraph){self.0.borrow_mut().f_graph=value;}
}

struct B_N_PluginsEventIncrement_2 {
    identity: std::rc::Rc<()>,
    f_type: crate::public_types::S_d6f289b8d28a5db2a1bb96b9f184bde4c8e72601edce6f10bbb384995b52ff72,
    f_id: crate::wire::WireText,
    f_rev: crate::wire::WireText,
}
#[derive(Clone)] pub struct N_PluginsEventIncrement_2(std::rc::Rc<std::cell::RefCell<B_N_PluginsEventIncrement_2>>);
impl N_PluginsEventIncrement_2 {
    pub fn new(f_type: crate::public_types::S_d6f289b8d28a5db2a1bb96b9f184bde4c8e72601edce6f10bbb384995b52ff72, f_id: crate::wire::WireText, f_rev: crate::wire::WireText)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_PluginsEventIncrement_2{identity: std::rc::Rc::new(()), f_type, f_id, f_rev})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_type(&self)->crate::public_types::S_d6f289b8d28a5db2a1bb96b9f184bde4c8e72601edce6f10bbb384995b52ff72{self.0.borrow().f_type.clone()}
    pub fn set_f_type(&self,value:crate::public_types::S_d6f289b8d28a5db2a1bb96b9f184bde4c8e72601edce6f10bbb384995b52ff72){self.0.borrow_mut().f_type=value;}
    pub fn f_id(&self)->crate::wire::WireText{self.0.borrow().f_id.clone()}
    pub fn set_f_id(&self,value:crate::wire::WireText){self.0.borrow_mut().f_id=value;}
    pub fn f_rev(&self)->crate::wire::WireText{self.0.borrow().f_rev.clone()}
    pub fn set_f_rev(&self,value:crate::wire::WireText){self.0.borrow_mut().f_rev=value;}
}
pub struct Z_N_PluginsEventIncrement_2 {
    f_type: crate::public_types::S_d6f289b8d28a5db2a1bb96b9f184bde4c8e72601edce6f10bbb384995b52ff72,
    f_id: crate::wire::WireText,
    f_rev: crate::wire::WireText,
}
impl Z_N_PluginsEventIncrement_2 {
    pub fn new(f_type: crate::public_types::S_d6f289b8d28a5db2a1bb96b9f184bde4c8e72601edce6f10bbb384995b52ff72, f_id: crate::wire::WireText, f_rev: crate::wire::WireText)->Self{Self{f_type, f_id, f_rev}}
    pub fn f_type(&self)->&crate::public_types::S_d6f289b8d28a5db2a1bb96b9f184bde4c8e72601edce6f10bbb384995b52ff72{&self.f_type}
    pub fn f_id(&self)->&crate::wire::WireText{&self.f_id}
    pub fn f_rev(&self)->&crate::wire::WireText{&self.f_rev}
}

#[derive(Clone)] pub enum U_PluginsEventIncrement_0 { V0(crate::public_types::port_types_7327b40c52d1::N_PluginsEventIncrement_1), V1(crate::public_types::port_types_7327b40c52d1::N_PluginsEventIncrement_2) }

pub type T_PluginsEventIncrement = crate::public_types::port_types_7327b40c52d1::U_PluginsEventIncrement_0;

struct B_N_PluginsEventFrame_1 {
    identity: std::rc::Rc<()>,
    f_type: crate::public_types::S_09249cdcf298d0a82544479d25b03416802842ba939e227ac3b17c3085b87855,
    f_graph: crate::public_types::port_manifest_5b0b22d74ad6::T_WebBootGraph,
}
#[derive(Clone)] pub struct N_PluginsEventFrame_1(std::rc::Rc<std::cell::RefCell<B_N_PluginsEventFrame_1>>);
impl N_PluginsEventFrame_1 {
    pub fn new(f_type: crate::public_types::S_09249cdcf298d0a82544479d25b03416802842ba939e227ac3b17c3085b87855, f_graph: crate::public_types::port_manifest_5b0b22d74ad6::T_WebBootGraph)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_PluginsEventFrame_1{identity: std::rc::Rc::new(()), f_type, f_graph})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_type(&self)->crate::public_types::S_09249cdcf298d0a82544479d25b03416802842ba939e227ac3b17c3085b87855{self.0.borrow().f_type.clone()}
    pub fn set_f_type(&self,value:crate::public_types::S_09249cdcf298d0a82544479d25b03416802842ba939e227ac3b17c3085b87855){self.0.borrow_mut().f_type=value;}
    pub fn f_graph(&self)->crate::public_types::port_manifest_5b0b22d74ad6::T_WebBootGraph{self.0.borrow().f_graph.clone()}
    pub fn set_f_graph(&self,value:crate::public_types::port_manifest_5b0b22d74ad6::T_WebBootGraph){self.0.borrow_mut().f_graph=value;}
}

struct B_N_PluginsEventFrame_2 {
    identity: std::rc::Rc<()>,
    f_type: crate::public_types::S_d6f289b8d28a5db2a1bb96b9f184bde4c8e72601edce6f10bbb384995b52ff72,
    f_id: crate::wire::WireText,
    f_rev: crate::wire::WireText,
}
#[derive(Clone)] pub struct N_PluginsEventFrame_2(std::rc::Rc<std::cell::RefCell<B_N_PluginsEventFrame_2>>);
impl N_PluginsEventFrame_2 {
    pub fn new(f_type: crate::public_types::S_d6f289b8d28a5db2a1bb96b9f184bde4c8e72601edce6f10bbb384995b52ff72, f_id: crate::wire::WireText, f_rev: crate::wire::WireText)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_PluginsEventFrame_2{identity: std::rc::Rc::new(()), f_type, f_id, f_rev})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_type(&self)->crate::public_types::S_d6f289b8d28a5db2a1bb96b9f184bde4c8e72601edce6f10bbb384995b52ff72{self.0.borrow().f_type.clone()}
    pub fn set_f_type(&self,value:crate::public_types::S_d6f289b8d28a5db2a1bb96b9f184bde4c8e72601edce6f10bbb384995b52ff72){self.0.borrow_mut().f_type=value;}
    pub fn f_id(&self)->crate::wire::WireText{self.0.borrow().f_id.clone()}
    pub fn set_f_id(&self,value:crate::wire::WireText){self.0.borrow_mut().f_id=value;}
    pub fn f_rev(&self)->crate::wire::WireText{self.0.borrow().f_rev.clone()}
    pub fn set_f_rev(&self,value:crate::wire::WireText){self.0.borrow_mut().f_rev=value;}
}
pub struct Z_N_PluginsEventFrame_2 {
    f_type: crate::public_types::S_d6f289b8d28a5db2a1bb96b9f184bde4c8e72601edce6f10bbb384995b52ff72,
    f_id: crate::wire::WireText,
    f_rev: crate::wire::WireText,
}
impl Z_N_PluginsEventFrame_2 {
    pub fn new(f_type: crate::public_types::S_d6f289b8d28a5db2a1bb96b9f184bde4c8e72601edce6f10bbb384995b52ff72, f_id: crate::wire::WireText, f_rev: crate::wire::WireText)->Self{Self{f_type, f_id, f_rev}}
    pub fn f_type(&self)->&crate::public_types::S_d6f289b8d28a5db2a1bb96b9f184bde4c8e72601edce6f10bbb384995b52ff72{&self.f_type}
    pub fn f_id(&self)->&crate::wire::WireText{&self.f_id}
    pub fn f_rev(&self)->&crate::wire::WireText{&self.f_rev}
}

#[derive(Clone)] pub enum U_PluginsEventFrame_0 { V0(crate::public_types::port_types_7327b40c52d1::T_PluginsEventBaseline), V1(crate::public_types::port_types_7327b40c52d1::N_PluginsEventFrame_1), V2(crate::public_types::port_types_7327b40c52d1::N_PluginsEventFrame_2) }

pub type T_PluginsEventFrame = crate::public_types::port_types_7327b40c52d1::U_PluginsEventFrame_0;


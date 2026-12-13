#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct B_N_PreToolDecision_1 {
    identity: std::rc::Rc<()>,
    f_kind: crate::public_types::S_5b9d259acc6973c29166116296cc5fe70db8820884091ee10b45e6e9d83c2c15,
}
#[derive(Clone)] pub struct N_PreToolDecision_1(std::rc::Rc<std::cell::RefCell<B_N_PreToolDecision_1>>);
impl N_PreToolDecision_1 {
    pub fn new(f_kind: crate::public_types::S_5b9d259acc6973c29166116296cc5fe70db8820884091ee10b45e6e9d83c2c15)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_PreToolDecision_1{identity: std::rc::Rc::new(()), f_kind})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_kind(&self)->crate::public_types::S_5b9d259acc6973c29166116296cc5fe70db8820884091ee10b45e6e9d83c2c15{self.0.borrow().f_kind.clone()}
    pub fn set_f_kind(&self,value:crate::public_types::S_5b9d259acc6973c29166116296cc5fe70db8820884091ee10b45e6e9d83c2c15){self.0.borrow_mut().f_kind=value;}
}
pub struct Z_N_PreToolDecision_1 {
    f_kind: crate::public_types::S_5b9d259acc6973c29166116296cc5fe70db8820884091ee10b45e6e9d83c2c15,
}
impl Z_N_PreToolDecision_1 {
    pub fn new(f_kind: crate::public_types::S_5b9d259acc6973c29166116296cc5fe70db8820884091ee10b45e6e9d83c2c15)->Self{Self{f_kind}}
    pub fn f_kind(&self)->&crate::public_types::S_5b9d259acc6973c29166116296cc5fe70db8820884091ee10b45e6e9d83c2c15{&self.f_kind}
}

struct B_N_PreToolDecision_2 {
    identity: std::rc::Rc<()>,
    f_kind: crate::public_types::S_35dc5016ab6e8f18718ead70039ec87ad560c5a73e5dec9aa1fdb6c76ab4a584,
    f_reason: crate::wire::WireText,
    f_info: super::MaybeMissing<crate::public_types::port_contracts_1ec37cc93711::T_ToolErrorInfo>,
}
#[derive(Clone)] pub struct N_PreToolDecision_2(std::rc::Rc<std::cell::RefCell<B_N_PreToolDecision_2>>);
impl N_PreToolDecision_2 {
    pub fn new(f_kind: crate::public_types::S_35dc5016ab6e8f18718ead70039ec87ad560c5a73e5dec9aa1fdb6c76ab4a584, f_reason: crate::wire::WireText, f_info: super::MaybeMissing<crate::public_types::port_contracts_1ec37cc93711::T_ToolErrorInfo>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_PreToolDecision_2{identity: std::rc::Rc::new(()), f_kind, f_reason, f_info})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_kind(&self)->crate::public_types::S_35dc5016ab6e8f18718ead70039ec87ad560c5a73e5dec9aa1fdb6c76ab4a584{self.0.borrow().f_kind.clone()}
    pub fn set_f_kind(&self,value:crate::public_types::S_35dc5016ab6e8f18718ead70039ec87ad560c5a73e5dec9aa1fdb6c76ab4a584){self.0.borrow_mut().f_kind=value;}
    pub fn f_reason(&self)->crate::wire::WireText{self.0.borrow().f_reason.clone()}
    pub fn set_f_reason(&self,value:crate::wire::WireText){self.0.borrow_mut().f_reason=value;}
    pub fn f_info(&self)->super::MaybeMissing<crate::public_types::port_contracts_1ec37cc93711::T_ToolErrorInfo>{self.0.borrow().f_info.clone()}
    pub fn set_f_info(&self,value:super::MaybeMissing<crate::public_types::port_contracts_1ec37cc93711::T_ToolErrorInfo>){self.0.borrow_mut().f_info=value;}
}
pub struct Z_N_PreToolDecision_2 {
    f_kind: crate::public_types::S_35dc5016ab6e8f18718ead70039ec87ad560c5a73e5dec9aa1fdb6c76ab4a584,
    f_reason: crate::wire::WireText,
    f_info: super::MaybeMissing<super::Snapshot<crate::public_types::port_contracts_1ec37cc93711::F_ToolErrorInfo>>,
}
impl Z_N_PreToolDecision_2 {
    pub fn new(f_kind: crate::public_types::S_35dc5016ab6e8f18718ead70039ec87ad560c5a73e5dec9aa1fdb6c76ab4a584, f_reason: crate::wire::WireText, f_info: super::MaybeMissing<super::Snapshot<crate::public_types::port_contracts_1ec37cc93711::F_ToolErrorInfo>>)->Self{Self{f_kind, f_reason, f_info}}
    pub fn f_kind(&self)->&crate::public_types::S_35dc5016ab6e8f18718ead70039ec87ad560c5a73e5dec9aa1fdb6c76ab4a584{&self.f_kind}
    pub fn f_reason(&self)->&crate::wire::WireText{&self.f_reason}
    pub fn f_info(&self)->&super::MaybeMissing<super::Snapshot<crate::public_types::port_contracts_1ec37cc93711::F_ToolErrorInfo>>{&self.f_info}
}

struct B_N_PreToolDecision_3 {
    identity: std::rc::Rc<()>,
    f_kind: crate::public_types::S_83de6c23768a3f3d45062c2222faf1b857db3f7d181fe29323cb7f73300ca16a,
}
#[derive(Clone)] pub struct N_PreToolDecision_3(std::rc::Rc<std::cell::RefCell<B_N_PreToolDecision_3>>);
impl N_PreToolDecision_3 {
    pub fn new(f_kind: crate::public_types::S_83de6c23768a3f3d45062c2222faf1b857db3f7d181fe29323cb7f73300ca16a)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_PreToolDecision_3{identity: std::rc::Rc::new(()), f_kind})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_kind(&self)->crate::public_types::S_83de6c23768a3f3d45062c2222faf1b857db3f7d181fe29323cb7f73300ca16a{self.0.borrow().f_kind.clone()}
    pub fn set_f_kind(&self,value:crate::public_types::S_83de6c23768a3f3d45062c2222faf1b857db3f7d181fe29323cb7f73300ca16a){self.0.borrow_mut().f_kind=value;}
}
pub struct Z_N_PreToolDecision_3 {
    f_kind: crate::public_types::S_83de6c23768a3f3d45062c2222faf1b857db3f7d181fe29323cb7f73300ca16a,
}
impl Z_N_PreToolDecision_3 {
    pub fn new(f_kind: crate::public_types::S_83de6c23768a3f3d45062c2222faf1b857db3f7d181fe29323cb7f73300ca16a)->Self{Self{f_kind}}
    pub fn f_kind(&self)->&crate::public_types::S_83de6c23768a3f3d45062c2222faf1b857db3f7d181fe29323cb7f73300ca16a{&self.f_kind}
}

#[derive(Clone)] pub struct Q_PreToolDecision_5(super::ReadonlyDictionary<crate::wire::WireText>);
impl Q_PreToolDecision_5 {
    pub fn try_from_dictionary(d:&super::ReadonlyDictionary<crate::wire::WireText>)->Option<Self>{(matches!(d.get_own(&[101,110]),super::MaybeMissing::Present(_))).then(||Self(d.clone()))}
    pub fn dictionary(&self)->super::ReadonlyDictionary<crate::wire::WireText>{self.0.clone()}
    pub fn get_own(&self,key:&[u16])->super::MaybeMissing<crate::wire::WireText>{self.0.get_own(key)}
    pub fn same_object(&self,other:&Self)->bool{self.0.same_object(&other.0)}
}

struct B_N_PreToolDecision_4 {
    identity: std::rc::Rc<()>,
    f_kind: crate::public_types::S_3c30bd1985bb04a647c0536ba1d659dfaf2f56e7df08ce04ee4450472a539b1d,
    f_reason: super::MaybeMissing<crate::wire::WireText>,
    f_displayReason: super::MaybeMissing<crate::public_types::port_contracts_1ec37cc93711::Q_PreToolDecision_5>,
}
#[derive(Clone)] pub struct N_PreToolDecision_4(std::rc::Rc<std::cell::RefCell<B_N_PreToolDecision_4>>);
impl N_PreToolDecision_4 {
    pub fn new(f_kind: crate::public_types::S_3c30bd1985bb04a647c0536ba1d659dfaf2f56e7df08ce04ee4450472a539b1d, f_reason: super::MaybeMissing<crate::wire::WireText>, f_displayReason: super::MaybeMissing<crate::public_types::port_contracts_1ec37cc93711::Q_PreToolDecision_5>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_PreToolDecision_4{identity: std::rc::Rc::new(()), f_kind, f_reason, f_displayReason})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_kind(&self)->crate::public_types::S_3c30bd1985bb04a647c0536ba1d659dfaf2f56e7df08ce04ee4450472a539b1d{self.0.borrow().f_kind.clone()}
    pub fn set_f_kind(&self,value:crate::public_types::S_3c30bd1985bb04a647c0536ba1d659dfaf2f56e7df08ce04ee4450472a539b1d){self.0.borrow_mut().f_kind=value;}
    pub fn f_reason(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_reason.clone()}
    pub fn set_f_reason(&self,value:super::MaybeMissing<crate::wire::WireText>){self.0.borrow_mut().f_reason=value;}
    pub fn f_displayReason(&self)->super::MaybeMissing<crate::public_types::port_contracts_1ec37cc93711::Q_PreToolDecision_5>{self.0.borrow().f_displayReason.clone()}
    pub fn set_f_displayReason(&self,value:super::MaybeMissing<crate::public_types::port_contracts_1ec37cc93711::Q_PreToolDecision_5>){self.0.borrow_mut().f_displayReason=value;}
}

#[derive(Clone)] pub enum U_PreToolDecision_0 { V0(crate::public_types::port_contracts_1ec37cc93711::N_PreToolDecision_1), V1(crate::public_types::port_contracts_1ec37cc93711::N_PreToolDecision_2), V2(crate::public_types::port_contracts_1ec37cc93711::N_PreToolDecision_3), V3(crate::public_types::port_contracts_1ec37cc93711::N_PreToolDecision_4) }

pub type T_PreToolDecision = crate::public_types::port_contracts_1ec37cc93711::U_PreToolDecision_0;

struct D_ToolErrorInfo {
    identity: std::rc::Rc<()>,
    f_name: crate::wire::WireText,
    f_code: crate::wire::WireText,
    f_reason: super::MaybeMissing<crate::wire::WireText>,
}
#[derive(Clone)] pub struct T_ToolErrorInfo(std::rc::Rc<std::cell::RefCell<D_ToolErrorInfo>>);
impl T_ToolErrorInfo {
    pub fn new(f_name: crate::wire::WireText, f_code: crate::wire::WireText, f_reason: super::MaybeMissing<crate::wire::WireText>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_ToolErrorInfo{identity: std::rc::Rc::new(()), f_name, f_code, f_reason})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_name(&self)->crate::wire::WireText{self.0.borrow().f_name.clone()}
    pub fn set_f_name(&self,value:crate::wire::WireText){self.0.borrow_mut().f_name=value;}
    pub fn f_code(&self)->crate::wire::WireText{self.0.borrow().f_code.clone()}
    pub fn set_f_code(&self,value:crate::wire::WireText){self.0.borrow_mut().f_code=value;}
    pub fn f_reason(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_reason.clone()}
    pub fn set_f_reason(&self,value:super::MaybeMissing<crate::wire::WireText>){self.0.borrow_mut().f_reason=value;}
}
pub struct F_ToolErrorInfo {
    f_name: crate::wire::WireText,
    f_code: crate::wire::WireText,
    f_reason: super::MaybeMissing<crate::wire::WireText>,
}
impl F_ToolErrorInfo {
    pub fn new(f_name: crate::wire::WireText, f_code: crate::wire::WireText, f_reason: super::MaybeMissing<crate::wire::WireText>)->Self{Self{f_name, f_code, f_reason}}
    pub fn f_name(&self)->&crate::wire::WireText{&self.f_name}
    pub fn f_code(&self)->&crate::wire::WireText{&self.f_code}
    pub fn f_reason(&self)->&super::MaybeMissing<crate::wire::WireText>{&self.f_reason}
}

struct D_ToolRestriction {
    identity: std::rc::Rc<()>,
    f_allow: super::MaybeMissing<super::ReadonlyArray<crate::wire::WireText>>,
    f_deny: super::MaybeMissing<super::ReadonlyArray<crate::wire::WireText>>,
}
#[derive(Clone)] pub struct T_ToolRestriction(std::rc::Rc<std::cell::RefCell<D_ToolRestriction>>);
impl T_ToolRestriction {
    pub fn new(f_allow: super::MaybeMissing<super::ReadonlyArray<crate::wire::WireText>>, f_deny: super::MaybeMissing<super::ReadonlyArray<crate::wire::WireText>>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_ToolRestriction{identity: std::rc::Rc::new(()), f_allow, f_deny})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_allow(&self)->super::MaybeMissing<super::ReadonlyArray<crate::wire::WireText>>{self.0.borrow().f_allow.clone()}
    pub fn f_deny(&self)->super::MaybeMissing<super::ReadonlyArray<crate::wire::WireText>>{self.0.borrow().f_deny.clone()}
}
pub struct F_ToolRestriction {
    f_allow: super::MaybeMissing<super::FrozenArray<crate::wire::WireText>>,
    f_deny: super::MaybeMissing<super::FrozenArray<crate::wire::WireText>>,
}
impl F_ToolRestriction {
    pub fn new(f_allow: super::MaybeMissing<super::FrozenArray<crate::wire::WireText>>, f_deny: super::MaybeMissing<super::FrozenArray<crate::wire::WireText>>)->Self{Self{f_allow, f_deny}}
    pub fn f_allow(&self)->&super::MaybeMissing<super::FrozenArray<crate::wire::WireText>>{&self.f_allow}
    pub fn f_deny(&self)->&super::MaybeMissing<super::FrozenArray<crate::wire::WireText>>{&self.f_deny}
}


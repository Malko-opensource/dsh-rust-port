#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_PtcDispatchStartEventData {
    identity: std::rc::Rc<()>,
    f_rootCallId: crate::brands::port_brand_11ab5567af1f::T_ToolCallId,
    f_parentCallId: crate::brands::port_brand_11ab5567af1f::T_ToolCallId,
    f_subCallId: crate::brands::port_brand_11ab5567af1f::T_ToolCallId,
    f_name: crate::wire::WireText,
    f_arguments: super::Unknown,
}
#[derive(Clone)] pub struct T_PtcDispatchStartEventData(std::rc::Rc<std::cell::RefCell<D_PtcDispatchStartEventData>>);
impl T_PtcDispatchStartEventData {
    pub fn new(f_rootCallId: crate::brands::port_brand_11ab5567af1f::T_ToolCallId, f_parentCallId: crate::brands::port_brand_11ab5567af1f::T_ToolCallId, f_subCallId: crate::brands::port_brand_11ab5567af1f::T_ToolCallId, f_name: crate::wire::WireText, f_arguments: super::Unknown)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_PtcDispatchStartEventData{identity: std::rc::Rc::new(()), f_rootCallId, f_parentCallId, f_subCallId, f_name, f_arguments})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_rootCallId(&self)->crate::brands::port_brand_11ab5567af1f::T_ToolCallId{self.0.borrow().f_rootCallId.clone()}
    pub fn set_f_rootCallId(&self,value:crate::brands::port_brand_11ab5567af1f::T_ToolCallId){self.0.borrow_mut().f_rootCallId=value;}
    pub fn f_parentCallId(&self)->crate::brands::port_brand_11ab5567af1f::T_ToolCallId{self.0.borrow().f_parentCallId.clone()}
    pub fn set_f_parentCallId(&self,value:crate::brands::port_brand_11ab5567af1f::T_ToolCallId){self.0.borrow_mut().f_parentCallId=value;}
    pub fn f_subCallId(&self)->crate::brands::port_brand_11ab5567af1f::T_ToolCallId{self.0.borrow().f_subCallId.clone()}
    pub fn set_f_subCallId(&self,value:crate::brands::port_brand_11ab5567af1f::T_ToolCallId){self.0.borrow_mut().f_subCallId=value;}
    pub fn f_name(&self)->crate::wire::WireText{self.0.borrow().f_name.clone()}
    pub fn set_f_name(&self,value:crate::wire::WireText){self.0.borrow_mut().f_name=value;}
    pub fn f_arguments(&self)->super::Unknown{self.0.borrow().f_arguments.clone()}
    pub fn set_f_arguments(&self,value:super::Unknown){self.0.borrow_mut().f_arguments=value;}
}


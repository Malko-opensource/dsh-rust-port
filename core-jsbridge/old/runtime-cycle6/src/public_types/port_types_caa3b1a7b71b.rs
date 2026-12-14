#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_ProgramImportRequest {
    identity: std::rc::Rc<()>,
    f_specifier: crate::wire::WireText,
    f_referrer: crate::wire::WireText,
    f_attributes: super::ReadonlyDictionary<super::MaybeUndefined<crate::wire::WireText>>,
}
#[derive(Clone)] pub struct T_ProgramImportRequest(std::rc::Rc<std::cell::RefCell<D_ProgramImportRequest>>);
impl T_ProgramImportRequest {
    pub fn new(f_specifier: crate::wire::WireText, f_referrer: crate::wire::WireText, f_attributes: super::ReadonlyDictionary<super::MaybeUndefined<crate::wire::WireText>>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_ProgramImportRequest{identity: std::rc::Rc::new(()), f_specifier, f_referrer, f_attributes})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_specifier(&self)->crate::wire::WireText{self.0.borrow().f_specifier.clone()}
    pub fn set_f_specifier(&self,value:crate::wire::WireText){self.0.borrow_mut().f_specifier=value;}
    pub fn f_referrer(&self)->crate::wire::WireText{self.0.borrow().f_referrer.clone()}
    pub fn set_f_referrer(&self,value:crate::wire::WireText){self.0.borrow_mut().f_referrer=value;}
    pub fn f_attributes(&self)->super::ReadonlyDictionary<super::MaybeUndefined<crate::wire::WireText>>{self.0.borrow().f_attributes.clone()}
    pub fn set_f_attributes(&self,value:super::ReadonlyDictionary<super::MaybeUndefined<crate::wire::WireText>>){self.0.borrow_mut().f_attributes=value;}
}

struct B_N_ProgramImportResult_1 {
    identity: std::rc::Rc<()>,
    f_type: crate::public_types::S_ed954e41fa3f395cec1efad3a62700fe6cef1c2e7f39e9ac3f32207ee2542fb2,
}
#[derive(Clone)] pub struct N_ProgramImportResult_1(std::rc::Rc<std::cell::RefCell<B_N_ProgramImportResult_1>>);
impl N_ProgramImportResult_1 {
    pub fn new(f_type: crate::public_types::S_ed954e41fa3f395cec1efad3a62700fe6cef1c2e7f39e9ac3f32207ee2542fb2)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_ProgramImportResult_1{identity: std::rc::Rc::new(()), f_type})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_type(&self)->crate::public_types::S_ed954e41fa3f395cec1efad3a62700fe6cef1c2e7f39e9ac3f32207ee2542fb2{self.0.borrow().f_type.clone()}
    pub fn set_f_type(&self,value:crate::public_types::S_ed954e41fa3f395cec1efad3a62700fe6cef1c2e7f39e9ac3f32207ee2542fb2){self.0.borrow_mut().f_type=value;}
}
pub struct Z_N_ProgramImportResult_1 {
    f_type: crate::public_types::S_ed954e41fa3f395cec1efad3a62700fe6cef1c2e7f39e9ac3f32207ee2542fb2,
}
impl Z_N_ProgramImportResult_1 {
    pub fn new(f_type: crate::public_types::S_ed954e41fa3f395cec1efad3a62700fe6cef1c2e7f39e9ac3f32207ee2542fb2)->Self{Self{f_type}}
    pub fn f_type(&self)->&crate::public_types::S_ed954e41fa3f395cec1efad3a62700fe6cef1c2e7f39e9ac3f32207ee2542fb2{&self.f_type}
}

struct B_N_ProgramImportResult_2 {
    identity: std::rc::Rc<()>,
    f_type: crate::public_types::S_58c160a12ec830590b33f1ea125fc6e36b7a710c8dd76ca80a8275d7a57df0ee,
    f_specifier: crate::wire::WireText,
}
#[derive(Clone)] pub struct N_ProgramImportResult_2(std::rc::Rc<std::cell::RefCell<B_N_ProgramImportResult_2>>);
impl N_ProgramImportResult_2 {
    pub fn new(f_type: crate::public_types::S_58c160a12ec830590b33f1ea125fc6e36b7a710c8dd76ca80a8275d7a57df0ee, f_specifier: crate::wire::WireText)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_ProgramImportResult_2{identity: std::rc::Rc::new(()), f_type, f_specifier})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_type(&self)->crate::public_types::S_58c160a12ec830590b33f1ea125fc6e36b7a710c8dd76ca80a8275d7a57df0ee{self.0.borrow().f_type.clone()}
    pub fn set_f_type(&self,value:crate::public_types::S_58c160a12ec830590b33f1ea125fc6e36b7a710c8dd76ca80a8275d7a57df0ee){self.0.borrow_mut().f_type=value;}
    pub fn f_specifier(&self)->crate::wire::WireText{self.0.borrow().f_specifier.clone()}
    pub fn set_f_specifier(&self,value:crate::wire::WireText){self.0.borrow_mut().f_specifier=value;}
}
pub struct Z_N_ProgramImportResult_2 {
    f_type: crate::public_types::S_58c160a12ec830590b33f1ea125fc6e36b7a710c8dd76ca80a8275d7a57df0ee,
    f_specifier: crate::wire::WireText,
}
impl Z_N_ProgramImportResult_2 {
    pub fn new(f_type: crate::public_types::S_58c160a12ec830590b33f1ea125fc6e36b7a710c8dd76ca80a8275d7a57df0ee, f_specifier: crate::wire::WireText)->Self{Self{f_type, f_specifier}}
    pub fn f_type(&self)->&crate::public_types::S_58c160a12ec830590b33f1ea125fc6e36b7a710c8dd76ca80a8275d7a57df0ee{&self.f_type}
    pub fn f_specifier(&self)->&crate::wire::WireText{&self.f_specifier}
}

struct B_N_ProgramImportResult_3 {
    identity: std::rc::Rc<()>,
    f_type: crate::public_types::S_b081115ed16a01cb30b7d14793a64013c764c6e092f5335fa90d29a01c7585fd,
    f_exports: super::Dictionary<super::Unknown>,
}
#[derive(Clone)] pub struct N_ProgramImportResult_3(std::rc::Rc<std::cell::RefCell<B_N_ProgramImportResult_3>>);
impl N_ProgramImportResult_3 {
    pub fn new(f_type: crate::public_types::S_b081115ed16a01cb30b7d14793a64013c764c6e092f5335fa90d29a01c7585fd, f_exports: super::Dictionary<super::Unknown>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_ProgramImportResult_3{identity: std::rc::Rc::new(()), f_type, f_exports})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_type(&self)->crate::public_types::S_b081115ed16a01cb30b7d14793a64013c764c6e092f5335fa90d29a01c7585fd{self.0.borrow().f_type.clone()}
    pub fn set_f_type(&self,value:crate::public_types::S_b081115ed16a01cb30b7d14793a64013c764c6e092f5335fa90d29a01c7585fd){self.0.borrow_mut().f_type=value;}
    pub fn f_exports(&self)->super::Dictionary<super::Unknown>{self.0.borrow().f_exports.clone()}
    pub fn set_f_exports(&self,value:super::Dictionary<super::Unknown>){self.0.borrow_mut().f_exports=value;}
}

#[derive(Clone)] pub enum U_ProgramImportResult_0 { V0(crate::public_types::port_types_caa3b1a7b71b::N_ProgramImportResult_1), V1(crate::public_types::port_types_caa3b1a7b71b::N_ProgramImportResult_2), V2(crate::public_types::port_types_caa3b1a7b71b::N_ProgramImportResult_3) }

pub type T_ProgramImportResult = crate::public_types::port_types_caa3b1a7b71b::U_ProgramImportResult_0;


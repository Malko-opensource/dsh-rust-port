#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_ForgeFailure {
    identity: std::rc::Rc<()>,
    f_code: crate::public_types::S_2fb70f23625ad88e76461e00f38596be87302ac7dd0f8c3fe2b22f6861dea9c3,
    f_message: crate::wire::WireText,
}
#[derive(Clone)] pub struct T_ForgeFailure(std::rc::Rc<std::cell::RefCell<D_ForgeFailure>>);
impl T_ForgeFailure {
    pub fn new(f_code: crate::public_types::S_2fb70f23625ad88e76461e00f38596be87302ac7dd0f8c3fe2b22f6861dea9c3, f_message: crate::wire::WireText)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_ForgeFailure{identity: std::rc::Rc::new(()), f_code, f_message})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_code(&self)->crate::public_types::S_2fb70f23625ad88e76461e00f38596be87302ac7dd0f8c3fe2b22f6861dea9c3{self.0.borrow().f_code.clone()}
    pub fn f_message(&self)->crate::wire::WireText{self.0.borrow().f_message.clone()}
}
pub struct F_ForgeFailure {
    f_code: crate::public_types::S_2fb70f23625ad88e76461e00f38596be87302ac7dd0f8c3fe2b22f6861dea9c3,
    f_message: crate::wire::WireText,
}
impl F_ForgeFailure {
    pub fn new(f_code: crate::public_types::S_2fb70f23625ad88e76461e00f38596be87302ac7dd0f8c3fe2b22f6861dea9c3, f_message: crate::wire::WireText)->Self{Self{f_code, f_message}}
    pub fn f_code(&self)->&crate::public_types::S_2fb70f23625ad88e76461e00f38596be87302ac7dd0f8c3fe2b22f6861dea9c3{&self.f_code}
    pub fn f_message(&self)->&crate::wire::WireText{&self.f_message}
}

struct D_ForgeActionFailure {
    identity: std::rc::Rc<()>,
    f_code: crate::public_types::S_913455d583352833649acd90eb53006e464f695d69dc1ff776022b1b9550d619,
    f_message: crate::wire::WireText,
}
#[derive(Clone)] pub struct T_ForgeActionFailure(std::rc::Rc<std::cell::RefCell<D_ForgeActionFailure>>);
impl T_ForgeActionFailure {
    pub fn new(f_code: crate::public_types::S_913455d583352833649acd90eb53006e464f695d69dc1ff776022b1b9550d619, f_message: crate::wire::WireText)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_ForgeActionFailure{identity: std::rc::Rc::new(()), f_code, f_message})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_code(&self)->crate::public_types::S_913455d583352833649acd90eb53006e464f695d69dc1ff776022b1b9550d619{self.0.borrow().f_code.clone()}
    pub fn f_message(&self)->crate::wire::WireText{self.0.borrow().f_message.clone()}
}
pub struct F_ForgeActionFailure {
    f_code: crate::public_types::S_913455d583352833649acd90eb53006e464f695d69dc1ff776022b1b9550d619,
    f_message: crate::wire::WireText,
}
impl F_ForgeActionFailure {
    pub fn new(f_code: crate::public_types::S_913455d583352833649acd90eb53006e464f695d69dc1ff776022b1b9550d619, f_message: crate::wire::WireText)->Self{Self{f_code, f_message}}
    pub fn f_code(&self)->&crate::public_types::S_913455d583352833649acd90eb53006e464f695d69dc1ff776022b1b9550d619{&self.f_code}
    pub fn f_message(&self)->&crate::wire::WireText{&self.f_message}
}


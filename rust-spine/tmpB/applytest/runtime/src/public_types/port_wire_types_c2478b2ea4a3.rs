#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct B_N_WireInput_1 {
    identity: std::rc::Rc<()>,
    f_type: crate::public_types::S_3fe5850a7e2e9ae6b1f23c333f2ffbe21495fde945b6485d24fcf58169414f8b,
    f_text: crate::wire::WireText,
}
#[derive(Clone)] pub struct N_WireInput_1(std::rc::Rc<std::cell::RefCell<B_N_WireInput_1>>);
impl N_WireInput_1 {
    pub fn new(f_type: crate::public_types::S_3fe5850a7e2e9ae6b1f23c333f2ffbe21495fde945b6485d24fcf58169414f8b, f_text: crate::wire::WireText)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_WireInput_1{identity: std::rc::Rc::new(()), f_type, f_text})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_type(&self)->crate::public_types::S_3fe5850a7e2e9ae6b1f23c333f2ffbe21495fde945b6485d24fcf58169414f8b{self.0.borrow().f_type.clone()}
    pub fn set_f_type(&self,value:crate::public_types::S_3fe5850a7e2e9ae6b1f23c333f2ffbe21495fde945b6485d24fcf58169414f8b){self.0.borrow_mut().f_type=value;}
    pub fn f_text(&self)->crate::wire::WireText{self.0.borrow().f_text.clone()}
    pub fn set_f_text(&self,value:crate::wire::WireText){self.0.borrow_mut().f_text=value;}
}
pub struct Z_N_WireInput_1 {
    f_type: crate::public_types::S_3fe5850a7e2e9ae6b1f23c333f2ffbe21495fde945b6485d24fcf58169414f8b,
    f_text: crate::wire::WireText,
}
impl Z_N_WireInput_1 {
    pub fn new(f_type: crate::public_types::S_3fe5850a7e2e9ae6b1f23c333f2ffbe21495fde945b6485d24fcf58169414f8b, f_text: crate::wire::WireText)->Self{Self{f_type, f_text}}
    pub fn f_type(&self)->&crate::public_types::S_3fe5850a7e2e9ae6b1f23c333f2ffbe21495fde945b6485d24fcf58169414f8b{&self.f_type}
    pub fn f_text(&self)->&crate::wire::WireText{&self.f_text}
}

struct B_N_WireInput_3 {
    identity: std::rc::Rc<()>,
    f_type: crate::public_types::S_062261c15ce45baed9da05a2eb0bc57e8420c1dfae83996fab82ed0dfcdb69d3,
    f_media_type: crate::wire::WireText,
    f_data: crate::wire::WireText,
}
#[derive(Clone)] pub struct N_WireInput_3(std::rc::Rc<std::cell::RefCell<B_N_WireInput_3>>);
impl N_WireInput_3 {
    pub fn new(f_type: crate::public_types::S_062261c15ce45baed9da05a2eb0bc57e8420c1dfae83996fab82ed0dfcdb69d3, f_media_type: crate::wire::WireText, f_data: crate::wire::WireText)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_WireInput_3{identity: std::rc::Rc::new(()), f_type, f_media_type, f_data})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_type(&self)->crate::public_types::S_062261c15ce45baed9da05a2eb0bc57e8420c1dfae83996fab82ed0dfcdb69d3{self.0.borrow().f_type.clone()}
    pub fn set_f_type(&self,value:crate::public_types::S_062261c15ce45baed9da05a2eb0bc57e8420c1dfae83996fab82ed0dfcdb69d3){self.0.borrow_mut().f_type=value;}
    pub fn f_media_type(&self)->crate::wire::WireText{self.0.borrow().f_media_type.clone()}
    pub fn set_f_media_type(&self,value:crate::wire::WireText){self.0.borrow_mut().f_media_type=value;}
    pub fn f_data(&self)->crate::wire::WireText{self.0.borrow().f_data.clone()}
    pub fn set_f_data(&self,value:crate::wire::WireText){self.0.borrow_mut().f_data=value;}
}
pub struct Z_N_WireInput_3 {
    f_type: crate::public_types::S_062261c15ce45baed9da05a2eb0bc57e8420c1dfae83996fab82ed0dfcdb69d3,
    f_media_type: crate::wire::WireText,
    f_data: crate::wire::WireText,
}
impl Z_N_WireInput_3 {
    pub fn new(f_type: crate::public_types::S_062261c15ce45baed9da05a2eb0bc57e8420c1dfae83996fab82ed0dfcdb69d3, f_media_type: crate::wire::WireText, f_data: crate::wire::WireText)->Self{Self{f_type, f_media_type, f_data}}
    pub fn f_type(&self)->&crate::public_types::S_062261c15ce45baed9da05a2eb0bc57e8420c1dfae83996fab82ed0dfcdb69d3{&self.f_type}
    pub fn f_media_type(&self)->&crate::wire::WireText{&self.f_media_type}
    pub fn f_data(&self)->&crate::wire::WireText{&self.f_data}
}

struct B_N_WireInput_2 {
    identity: std::rc::Rc<()>,
    f_type: crate::public_types::S_8e79b7dd85a286cfaddb27aa4478164bb57630a417092935ff4fcd84025de0b5,
    f_source: crate::public_types::port_wire_types_c2478b2ea4a3::N_WireInput_3,
}
#[derive(Clone)] pub struct N_WireInput_2(std::rc::Rc<std::cell::RefCell<B_N_WireInput_2>>);
impl N_WireInput_2 {
    pub fn new(f_type: crate::public_types::S_8e79b7dd85a286cfaddb27aa4478164bb57630a417092935ff4fcd84025de0b5, f_source: crate::public_types::port_wire_types_c2478b2ea4a3::N_WireInput_3)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_WireInput_2{identity: std::rc::Rc::new(()), f_type, f_source})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_type(&self)->crate::public_types::S_8e79b7dd85a286cfaddb27aa4478164bb57630a417092935ff4fcd84025de0b5{self.0.borrow().f_type.clone()}
    pub fn set_f_type(&self,value:crate::public_types::S_8e79b7dd85a286cfaddb27aa4478164bb57630a417092935ff4fcd84025de0b5){self.0.borrow_mut().f_type=value;}
    pub fn f_source(&self)->crate::public_types::port_wire_types_c2478b2ea4a3::N_WireInput_3{self.0.borrow().f_source.clone()}
    pub fn set_f_source(&self,value:crate::public_types::port_wire_types_c2478b2ea4a3::N_WireInput_3){self.0.borrow_mut().f_source=value;}
}
pub struct Z_N_WireInput_2 {
    f_type: crate::public_types::S_8e79b7dd85a286cfaddb27aa4478164bb57630a417092935ff4fcd84025de0b5,
    f_source: super::Snapshot<crate::public_types::port_wire_types_c2478b2ea4a3::Z_N_WireInput_3>,
}
impl Z_N_WireInput_2 {
    pub fn new(f_type: crate::public_types::S_8e79b7dd85a286cfaddb27aa4478164bb57630a417092935ff4fcd84025de0b5, f_source: super::Snapshot<crate::public_types::port_wire_types_c2478b2ea4a3::Z_N_WireInput_3>)->Self{Self{f_type, f_source}}
    pub fn f_type(&self)->&crate::public_types::S_8e79b7dd85a286cfaddb27aa4478164bb57630a417092935ff4fcd84025de0b5{&self.f_type}
    pub fn f_source(&self)->&super::Snapshot<crate::public_types::port_wire_types_c2478b2ea4a3::Z_N_WireInput_3>{&self.f_source}
}

struct B_N_WireInput_5 {
    identity: std::rc::Rc<()>,
    f_type: crate::public_types::S_66a844ce6e5f9b5c99604c8d1a8ddebf2b7b2c55f1e50f91207bd118b51d7db2,
    f_file_id: crate::wire::WireText,
}
#[derive(Clone)] pub struct N_WireInput_5(std::rc::Rc<std::cell::RefCell<B_N_WireInput_5>>);
impl N_WireInput_5 {
    pub fn new(f_type: crate::public_types::S_66a844ce6e5f9b5c99604c8d1a8ddebf2b7b2c55f1e50f91207bd118b51d7db2, f_file_id: crate::wire::WireText)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_WireInput_5{identity: std::rc::Rc::new(()), f_type, f_file_id})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_type(&self)->crate::public_types::S_66a844ce6e5f9b5c99604c8d1a8ddebf2b7b2c55f1e50f91207bd118b51d7db2{self.0.borrow().f_type.clone()}
    pub fn set_f_type(&self,value:crate::public_types::S_66a844ce6e5f9b5c99604c8d1a8ddebf2b7b2c55f1e50f91207bd118b51d7db2){self.0.borrow_mut().f_type=value;}
    pub fn f_file_id(&self)->crate::wire::WireText{self.0.borrow().f_file_id.clone()}
    pub fn set_f_file_id(&self,value:crate::wire::WireText){self.0.borrow_mut().f_file_id=value;}
}
pub struct Z_N_WireInput_5 {
    f_type: crate::public_types::S_66a844ce6e5f9b5c99604c8d1a8ddebf2b7b2c55f1e50f91207bd118b51d7db2,
    f_file_id: crate::wire::WireText,
}
impl Z_N_WireInput_5 {
    pub fn new(f_type: crate::public_types::S_66a844ce6e5f9b5c99604c8d1a8ddebf2b7b2c55f1e50f91207bd118b51d7db2, f_file_id: crate::wire::WireText)->Self{Self{f_type, f_file_id}}
    pub fn f_type(&self)->&crate::public_types::S_66a844ce6e5f9b5c99604c8d1a8ddebf2b7b2c55f1e50f91207bd118b51d7db2{&self.f_type}
    pub fn f_file_id(&self)->&crate::wire::WireText{&self.f_file_id}
}

struct B_N_WireInput_4 {
    identity: std::rc::Rc<()>,
    f_type: crate::public_types::S_8e79b7dd85a286cfaddb27aa4478164bb57630a417092935ff4fcd84025de0b5,
    f_source: crate::public_types::port_wire_types_c2478b2ea4a3::N_WireInput_5,
}
#[derive(Clone)] pub struct N_WireInput_4(std::rc::Rc<std::cell::RefCell<B_N_WireInput_4>>);
impl N_WireInput_4 {
    pub fn new(f_type: crate::public_types::S_8e79b7dd85a286cfaddb27aa4478164bb57630a417092935ff4fcd84025de0b5, f_source: crate::public_types::port_wire_types_c2478b2ea4a3::N_WireInput_5)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_WireInput_4{identity: std::rc::Rc::new(()), f_type, f_source})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_type(&self)->crate::public_types::S_8e79b7dd85a286cfaddb27aa4478164bb57630a417092935ff4fcd84025de0b5{self.0.borrow().f_type.clone()}
    pub fn set_f_type(&self,value:crate::public_types::S_8e79b7dd85a286cfaddb27aa4478164bb57630a417092935ff4fcd84025de0b5){self.0.borrow_mut().f_type=value;}
    pub fn f_source(&self)->crate::public_types::port_wire_types_c2478b2ea4a3::N_WireInput_5{self.0.borrow().f_source.clone()}
    pub fn set_f_source(&self,value:crate::public_types::port_wire_types_c2478b2ea4a3::N_WireInput_5){self.0.borrow_mut().f_source=value;}
}
pub struct Z_N_WireInput_4 {
    f_type: crate::public_types::S_8e79b7dd85a286cfaddb27aa4478164bb57630a417092935ff4fcd84025de0b5,
    f_source: super::Snapshot<crate::public_types::port_wire_types_c2478b2ea4a3::Z_N_WireInput_5>,
}
impl Z_N_WireInput_4 {
    pub fn new(f_type: crate::public_types::S_8e79b7dd85a286cfaddb27aa4478164bb57630a417092935ff4fcd84025de0b5, f_source: super::Snapshot<crate::public_types::port_wire_types_c2478b2ea4a3::Z_N_WireInput_5>)->Self{Self{f_type, f_source}}
    pub fn f_type(&self)->&crate::public_types::S_8e79b7dd85a286cfaddb27aa4478164bb57630a417092935ff4fcd84025de0b5{&self.f_type}
    pub fn f_source(&self)->&super::Snapshot<crate::public_types::port_wire_types_c2478b2ea4a3::Z_N_WireInput_5>{&self.f_source}
}

#[derive(Clone)] pub enum U_WireInput_0 { V0(crate::public_types::port_wire_types_c2478b2ea4a3::N_WireInput_1), V1(crate::public_types::port_wire_types_c2478b2ea4a3::N_WireInput_2), V2(crate::public_types::port_wire_types_c2478b2ea4a3::N_WireInput_4) }

pub enum R_U_WireInput_0 { V0(super::Snapshot<crate::public_types::port_wire_types_c2478b2ea4a3::Z_N_WireInput_1>), V1(super::Snapshot<crate::public_types::port_wire_types_c2478b2ea4a3::Z_N_WireInput_2>), V2(super::Snapshot<crate::public_types::port_wire_types_c2478b2ea4a3::Z_N_WireInput_4>) }

pub type T_WireInput = crate::public_types::port_wire_types_c2478b2ea4a3::U_WireInput_0;

struct B_N_WireBlock_1 {
    identity: std::rc::Rc<()>,
    f_type: crate::public_types::S_3fe5850a7e2e9ae6b1f23c333f2ffbe21495fde945b6485d24fcf58169414f8b,
    f_text: crate::wire::WireText,
}
#[derive(Clone)] pub struct N_WireBlock_1(std::rc::Rc<std::cell::RefCell<B_N_WireBlock_1>>);
impl N_WireBlock_1 {
    pub fn new(f_type: crate::public_types::S_3fe5850a7e2e9ae6b1f23c333f2ffbe21495fde945b6485d24fcf58169414f8b, f_text: crate::wire::WireText)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_WireBlock_1{identity: std::rc::Rc::new(()), f_type, f_text})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_type(&self)->crate::public_types::S_3fe5850a7e2e9ae6b1f23c333f2ffbe21495fde945b6485d24fcf58169414f8b{self.0.borrow().f_type.clone()}
    pub fn set_f_type(&self,value:crate::public_types::S_3fe5850a7e2e9ae6b1f23c333f2ffbe21495fde945b6485d24fcf58169414f8b){self.0.borrow_mut().f_type=value;}
    pub fn f_text(&self)->crate::wire::WireText{self.0.borrow().f_text.clone()}
    pub fn set_f_text(&self,value:crate::wire::WireText){self.0.borrow_mut().f_text=value;}
}
pub struct Z_N_WireBlock_1 {
    f_type: crate::public_types::S_3fe5850a7e2e9ae6b1f23c333f2ffbe21495fde945b6485d24fcf58169414f8b,
    f_text: crate::wire::WireText,
}
impl Z_N_WireBlock_1 {
    pub fn new(f_type: crate::public_types::S_3fe5850a7e2e9ae6b1f23c333f2ffbe21495fde945b6485d24fcf58169414f8b, f_text: crate::wire::WireText)->Self{Self{f_type, f_text}}
    pub fn f_type(&self)->&crate::public_types::S_3fe5850a7e2e9ae6b1f23c333f2ffbe21495fde945b6485d24fcf58169414f8b{&self.f_type}
    pub fn f_text(&self)->&crate::wire::WireText{&self.f_text}
}

struct B_N_WireBlock_3 {
    identity: std::rc::Rc<()>,
    f_type: crate::public_types::S_062261c15ce45baed9da05a2eb0bc57e8420c1dfae83996fab82ed0dfcdb69d3,
    f_media_type: crate::wire::WireText,
    f_data: crate::wire::WireText,
}
#[derive(Clone)] pub struct N_WireBlock_3(std::rc::Rc<std::cell::RefCell<B_N_WireBlock_3>>);
impl N_WireBlock_3 {
    pub fn new(f_type: crate::public_types::S_062261c15ce45baed9da05a2eb0bc57e8420c1dfae83996fab82ed0dfcdb69d3, f_media_type: crate::wire::WireText, f_data: crate::wire::WireText)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_WireBlock_3{identity: std::rc::Rc::new(()), f_type, f_media_type, f_data})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_type(&self)->crate::public_types::S_062261c15ce45baed9da05a2eb0bc57e8420c1dfae83996fab82ed0dfcdb69d3{self.0.borrow().f_type.clone()}
    pub fn set_f_type(&self,value:crate::public_types::S_062261c15ce45baed9da05a2eb0bc57e8420c1dfae83996fab82ed0dfcdb69d3){self.0.borrow_mut().f_type=value;}
    pub fn f_media_type(&self)->crate::wire::WireText{self.0.borrow().f_media_type.clone()}
    pub fn set_f_media_type(&self,value:crate::wire::WireText){self.0.borrow_mut().f_media_type=value;}
    pub fn f_data(&self)->crate::wire::WireText{self.0.borrow().f_data.clone()}
    pub fn set_f_data(&self,value:crate::wire::WireText){self.0.borrow_mut().f_data=value;}
}
pub struct Z_N_WireBlock_3 {
    f_type: crate::public_types::S_062261c15ce45baed9da05a2eb0bc57e8420c1dfae83996fab82ed0dfcdb69d3,
    f_media_type: crate::wire::WireText,
    f_data: crate::wire::WireText,
}
impl Z_N_WireBlock_3 {
    pub fn new(f_type: crate::public_types::S_062261c15ce45baed9da05a2eb0bc57e8420c1dfae83996fab82ed0dfcdb69d3, f_media_type: crate::wire::WireText, f_data: crate::wire::WireText)->Self{Self{f_type, f_media_type, f_data}}
    pub fn f_type(&self)->&crate::public_types::S_062261c15ce45baed9da05a2eb0bc57e8420c1dfae83996fab82ed0dfcdb69d3{&self.f_type}
    pub fn f_media_type(&self)->&crate::wire::WireText{&self.f_media_type}
    pub fn f_data(&self)->&crate::wire::WireText{&self.f_data}
}

struct B_N_WireBlock_2 {
    identity: std::rc::Rc<()>,
    f_type: crate::public_types::S_8e79b7dd85a286cfaddb27aa4478164bb57630a417092935ff4fcd84025de0b5,
    f_source: crate::public_types::port_wire_types_c2478b2ea4a3::N_WireBlock_3,
}
#[derive(Clone)] pub struct N_WireBlock_2(std::rc::Rc<std::cell::RefCell<B_N_WireBlock_2>>);
impl N_WireBlock_2 {
    pub fn new(f_type: crate::public_types::S_8e79b7dd85a286cfaddb27aa4478164bb57630a417092935ff4fcd84025de0b5, f_source: crate::public_types::port_wire_types_c2478b2ea4a3::N_WireBlock_3)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_WireBlock_2{identity: std::rc::Rc::new(()), f_type, f_source})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_type(&self)->crate::public_types::S_8e79b7dd85a286cfaddb27aa4478164bb57630a417092935ff4fcd84025de0b5{self.0.borrow().f_type.clone()}
    pub fn set_f_type(&self,value:crate::public_types::S_8e79b7dd85a286cfaddb27aa4478164bb57630a417092935ff4fcd84025de0b5){self.0.borrow_mut().f_type=value;}
    pub fn f_source(&self)->crate::public_types::port_wire_types_c2478b2ea4a3::N_WireBlock_3{self.0.borrow().f_source.clone()}
    pub fn set_f_source(&self,value:crate::public_types::port_wire_types_c2478b2ea4a3::N_WireBlock_3){self.0.borrow_mut().f_source=value;}
}
pub struct Z_N_WireBlock_2 {
    f_type: crate::public_types::S_8e79b7dd85a286cfaddb27aa4478164bb57630a417092935ff4fcd84025de0b5,
    f_source: super::Snapshot<crate::public_types::port_wire_types_c2478b2ea4a3::Z_N_WireBlock_3>,
}
impl Z_N_WireBlock_2 {
    pub fn new(f_type: crate::public_types::S_8e79b7dd85a286cfaddb27aa4478164bb57630a417092935ff4fcd84025de0b5, f_source: super::Snapshot<crate::public_types::port_wire_types_c2478b2ea4a3::Z_N_WireBlock_3>)->Self{Self{f_type, f_source}}
    pub fn f_type(&self)->&crate::public_types::S_8e79b7dd85a286cfaddb27aa4478164bb57630a417092935ff4fcd84025de0b5{&self.f_type}
    pub fn f_source(&self)->&super::Snapshot<crate::public_types::port_wire_types_c2478b2ea4a3::Z_N_WireBlock_3>{&self.f_source}
}

struct B_N_WireBlock_5 {
    identity: std::rc::Rc<()>,
    f_type: crate::public_types::S_66a844ce6e5f9b5c99604c8d1a8ddebf2b7b2c55f1e50f91207bd118b51d7db2,
    f_file_id: crate::wire::WireText,
}
#[derive(Clone)] pub struct N_WireBlock_5(std::rc::Rc<std::cell::RefCell<B_N_WireBlock_5>>);
impl N_WireBlock_5 {
    pub fn new(f_type: crate::public_types::S_66a844ce6e5f9b5c99604c8d1a8ddebf2b7b2c55f1e50f91207bd118b51d7db2, f_file_id: crate::wire::WireText)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_WireBlock_5{identity: std::rc::Rc::new(()), f_type, f_file_id})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_type(&self)->crate::public_types::S_66a844ce6e5f9b5c99604c8d1a8ddebf2b7b2c55f1e50f91207bd118b51d7db2{self.0.borrow().f_type.clone()}
    pub fn set_f_type(&self,value:crate::public_types::S_66a844ce6e5f9b5c99604c8d1a8ddebf2b7b2c55f1e50f91207bd118b51d7db2){self.0.borrow_mut().f_type=value;}
    pub fn f_file_id(&self)->crate::wire::WireText{self.0.borrow().f_file_id.clone()}
    pub fn set_f_file_id(&self,value:crate::wire::WireText){self.0.borrow_mut().f_file_id=value;}
}
pub struct Z_N_WireBlock_5 {
    f_type: crate::public_types::S_66a844ce6e5f9b5c99604c8d1a8ddebf2b7b2c55f1e50f91207bd118b51d7db2,
    f_file_id: crate::wire::WireText,
}
impl Z_N_WireBlock_5 {
    pub fn new(f_type: crate::public_types::S_66a844ce6e5f9b5c99604c8d1a8ddebf2b7b2c55f1e50f91207bd118b51d7db2, f_file_id: crate::wire::WireText)->Self{Self{f_type, f_file_id}}
    pub fn f_type(&self)->&crate::public_types::S_66a844ce6e5f9b5c99604c8d1a8ddebf2b7b2c55f1e50f91207bd118b51d7db2{&self.f_type}
    pub fn f_file_id(&self)->&crate::wire::WireText{&self.f_file_id}
}

struct B_N_WireBlock_4 {
    identity: std::rc::Rc<()>,
    f_type: crate::public_types::S_8e79b7dd85a286cfaddb27aa4478164bb57630a417092935ff4fcd84025de0b5,
    f_source: crate::public_types::port_wire_types_c2478b2ea4a3::N_WireBlock_5,
}
#[derive(Clone)] pub struct N_WireBlock_4(std::rc::Rc<std::cell::RefCell<B_N_WireBlock_4>>);
impl N_WireBlock_4 {
    pub fn new(f_type: crate::public_types::S_8e79b7dd85a286cfaddb27aa4478164bb57630a417092935ff4fcd84025de0b5, f_source: crate::public_types::port_wire_types_c2478b2ea4a3::N_WireBlock_5)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_WireBlock_4{identity: std::rc::Rc::new(()), f_type, f_source})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_type(&self)->crate::public_types::S_8e79b7dd85a286cfaddb27aa4478164bb57630a417092935ff4fcd84025de0b5{self.0.borrow().f_type.clone()}
    pub fn set_f_type(&self,value:crate::public_types::S_8e79b7dd85a286cfaddb27aa4478164bb57630a417092935ff4fcd84025de0b5){self.0.borrow_mut().f_type=value;}
    pub fn f_source(&self)->crate::public_types::port_wire_types_c2478b2ea4a3::N_WireBlock_5{self.0.borrow().f_source.clone()}
    pub fn set_f_source(&self,value:crate::public_types::port_wire_types_c2478b2ea4a3::N_WireBlock_5){self.0.borrow_mut().f_source=value;}
}
pub struct Z_N_WireBlock_4 {
    f_type: crate::public_types::S_8e79b7dd85a286cfaddb27aa4478164bb57630a417092935ff4fcd84025de0b5,
    f_source: super::Snapshot<crate::public_types::port_wire_types_c2478b2ea4a3::Z_N_WireBlock_5>,
}
impl Z_N_WireBlock_4 {
    pub fn new(f_type: crate::public_types::S_8e79b7dd85a286cfaddb27aa4478164bb57630a417092935ff4fcd84025de0b5, f_source: super::Snapshot<crate::public_types::port_wire_types_c2478b2ea4a3::Z_N_WireBlock_5>)->Self{Self{f_type, f_source}}
    pub fn f_type(&self)->&crate::public_types::S_8e79b7dd85a286cfaddb27aa4478164bb57630a417092935ff4fcd84025de0b5{&self.f_type}
    pub fn f_source(&self)->&super::Snapshot<crate::public_types::port_wire_types_c2478b2ea4a3::Z_N_WireBlock_5>{&self.f_source}
}

struct B_N_WireBlock_7 {
    identity: std::rc::Rc<()>,
    f_type: crate::public_types::S_6d37aa39b0a4c7e9a2a64679a41382ca537e4909177ac92b624ac736a9d50c68,
    f_name: crate::wire::WireText,
}
#[derive(Clone)] pub struct N_WireBlock_7(std::rc::Rc<std::cell::RefCell<B_N_WireBlock_7>>);
impl N_WireBlock_7 {
    pub fn new(f_type: crate::public_types::S_6d37aa39b0a4c7e9a2a64679a41382ca537e4909177ac92b624ac736a9d50c68, f_name: crate::wire::WireText)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_WireBlock_7{identity: std::rc::Rc::new(()), f_type, f_name})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_type(&self)->crate::public_types::S_6d37aa39b0a4c7e9a2a64679a41382ca537e4909177ac92b624ac736a9d50c68{self.0.borrow().f_type.clone()}
    pub fn set_f_type(&self,value:crate::public_types::S_6d37aa39b0a4c7e9a2a64679a41382ca537e4909177ac92b624ac736a9d50c68){self.0.borrow_mut().f_type=value;}
    pub fn f_name(&self)->crate::wire::WireText{self.0.borrow().f_name.clone()}
    pub fn set_f_name(&self,value:crate::wire::WireText){self.0.borrow_mut().f_name=value;}
}
pub struct Z_N_WireBlock_7 {
    f_type: crate::public_types::S_6d37aa39b0a4c7e9a2a64679a41382ca537e4909177ac92b624ac736a9d50c68,
    f_name: crate::wire::WireText,
}
impl Z_N_WireBlock_7 {
    pub fn new(f_type: crate::public_types::S_6d37aa39b0a4c7e9a2a64679a41382ca537e4909177ac92b624ac736a9d50c68, f_name: crate::wire::WireText)->Self{Self{f_type, f_name}}
    pub fn f_type(&self)->&crate::public_types::S_6d37aa39b0a4c7e9a2a64679a41382ca537e4909177ac92b624ac736a9d50c68{&self.f_type}
    pub fn f_name(&self)->&crate::wire::WireText{&self.f_name}
}

struct B_N_WireBlock_6 {
    identity: std::rc::Rc<()>,
    f_type: crate::public_types::S_db2fe24de6dcf4047f27be402b7013ee31748772f16f1bc2ffb255f0e24964cc,
    f_tool: crate::public_types::port_wire_types_c2478b2ea4a3::N_WireBlock_7,
}
#[derive(Clone)] pub struct N_WireBlock_6(std::rc::Rc<std::cell::RefCell<B_N_WireBlock_6>>);
impl N_WireBlock_6 {
    pub fn new(f_type: crate::public_types::S_db2fe24de6dcf4047f27be402b7013ee31748772f16f1bc2ffb255f0e24964cc, f_tool: crate::public_types::port_wire_types_c2478b2ea4a3::N_WireBlock_7)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_WireBlock_6{identity: std::rc::Rc::new(()), f_type, f_tool})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_type(&self)->crate::public_types::S_db2fe24de6dcf4047f27be402b7013ee31748772f16f1bc2ffb255f0e24964cc{self.0.borrow().f_type.clone()}
    pub fn set_f_type(&self,value:crate::public_types::S_db2fe24de6dcf4047f27be402b7013ee31748772f16f1bc2ffb255f0e24964cc){self.0.borrow_mut().f_type=value;}
    pub fn f_tool(&self)->crate::public_types::port_wire_types_c2478b2ea4a3::N_WireBlock_7{self.0.borrow().f_tool.clone()}
    pub fn set_f_tool(&self,value:crate::public_types::port_wire_types_c2478b2ea4a3::N_WireBlock_7){self.0.borrow_mut().f_tool=value;}
}
pub struct Z_N_WireBlock_6 {
    f_type: crate::public_types::S_db2fe24de6dcf4047f27be402b7013ee31748772f16f1bc2ffb255f0e24964cc,
    f_tool: super::Snapshot<crate::public_types::port_wire_types_c2478b2ea4a3::Z_N_WireBlock_7>,
}
impl Z_N_WireBlock_6 {
    pub fn new(f_type: crate::public_types::S_db2fe24de6dcf4047f27be402b7013ee31748772f16f1bc2ffb255f0e24964cc, f_tool: super::Snapshot<crate::public_types::port_wire_types_c2478b2ea4a3::Z_N_WireBlock_7>)->Self{Self{f_type, f_tool}}
    pub fn f_type(&self)->&crate::public_types::S_db2fe24de6dcf4047f27be402b7013ee31748772f16f1bc2ffb255f0e24964cc{&self.f_type}
    pub fn f_tool(&self)->&super::Snapshot<crate::public_types::port_wire_types_c2478b2ea4a3::Z_N_WireBlock_7>{&self.f_tool}
}

struct B_N_WireBlock_8 {
    identity: std::rc::Rc<()>,
    f_type: crate::public_types::S_5e87b6eb83672527f87d62389b490dc012b5d351e437ec53a9945ccf2f999718,
    f_thinking: crate::wire::WireText,
    f_signature: super::MaybeMissing<crate::wire::WireText>,
}
#[derive(Clone)] pub struct N_WireBlock_8(std::rc::Rc<std::cell::RefCell<B_N_WireBlock_8>>);
impl N_WireBlock_8 {
    pub fn new(f_type: crate::public_types::S_5e87b6eb83672527f87d62389b490dc012b5d351e437ec53a9945ccf2f999718, f_thinking: crate::wire::WireText, f_signature: super::MaybeMissing<crate::wire::WireText>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_WireBlock_8{identity: std::rc::Rc::new(()), f_type, f_thinking, f_signature})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_type(&self)->crate::public_types::S_5e87b6eb83672527f87d62389b490dc012b5d351e437ec53a9945ccf2f999718{self.0.borrow().f_type.clone()}
    pub fn set_f_type(&self,value:crate::public_types::S_5e87b6eb83672527f87d62389b490dc012b5d351e437ec53a9945ccf2f999718){self.0.borrow_mut().f_type=value;}
    pub fn f_thinking(&self)->crate::wire::WireText{self.0.borrow().f_thinking.clone()}
    pub fn set_f_thinking(&self,value:crate::wire::WireText){self.0.borrow_mut().f_thinking=value;}
    pub fn f_signature(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_signature.clone()}
    pub fn set_f_signature(&self,value:super::MaybeMissing<crate::wire::WireText>){self.0.borrow_mut().f_signature=value;}
}
pub struct Z_N_WireBlock_8 {
    f_type: crate::public_types::S_5e87b6eb83672527f87d62389b490dc012b5d351e437ec53a9945ccf2f999718,
    f_thinking: crate::wire::WireText,
    f_signature: super::MaybeMissing<crate::wire::WireText>,
}
impl Z_N_WireBlock_8 {
    pub fn new(f_type: crate::public_types::S_5e87b6eb83672527f87d62389b490dc012b5d351e437ec53a9945ccf2f999718, f_thinking: crate::wire::WireText, f_signature: super::MaybeMissing<crate::wire::WireText>)->Self{Self{f_type, f_thinking, f_signature}}
    pub fn f_type(&self)->&crate::public_types::S_5e87b6eb83672527f87d62389b490dc012b5d351e437ec53a9945ccf2f999718{&self.f_type}
    pub fn f_thinking(&self)->&crate::wire::WireText{&self.f_thinking}
    pub fn f_signature(&self)->&super::MaybeMissing<crate::wire::WireText>{&self.f_signature}
}

struct B_N_WireBlock_9 {
    identity: std::rc::Rc<()>,
    f_type: crate::public_types::S_781b35a0a3ac53c9de5aeb158339d32844504f3bc2bbdbee15d04df79298c84b,
    f_id: crate::wire::WireText,
    f_name: crate::wire::WireText,
    f_input: super::Dictionary<super::Unknown>,
}
#[derive(Clone)] pub struct N_WireBlock_9(std::rc::Rc<std::cell::RefCell<B_N_WireBlock_9>>);
impl N_WireBlock_9 {
    pub fn new(f_type: crate::public_types::S_781b35a0a3ac53c9de5aeb158339d32844504f3bc2bbdbee15d04df79298c84b, f_id: crate::wire::WireText, f_name: crate::wire::WireText, f_input: super::Dictionary<super::Unknown>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_WireBlock_9{identity: std::rc::Rc::new(()), f_type, f_id, f_name, f_input})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_type(&self)->crate::public_types::S_781b35a0a3ac53c9de5aeb158339d32844504f3bc2bbdbee15d04df79298c84b{self.0.borrow().f_type.clone()}
    pub fn set_f_type(&self,value:crate::public_types::S_781b35a0a3ac53c9de5aeb158339d32844504f3bc2bbdbee15d04df79298c84b){self.0.borrow_mut().f_type=value;}
    pub fn f_id(&self)->crate::wire::WireText{self.0.borrow().f_id.clone()}
    pub fn set_f_id(&self,value:crate::wire::WireText){self.0.borrow_mut().f_id=value;}
    pub fn f_name(&self)->crate::wire::WireText{self.0.borrow().f_name.clone()}
    pub fn set_f_name(&self,value:crate::wire::WireText){self.0.borrow_mut().f_name=value;}
    pub fn f_input(&self)->super::Dictionary<super::Unknown>{self.0.borrow().f_input.clone()}
    pub fn set_f_input(&self,value:super::Dictionary<super::Unknown>){self.0.borrow_mut().f_input=value;}
}

struct B_N_WireBlock_10 {
    identity: std::rc::Rc<()>,
    f_type: crate::public_types::S_d31209333652bbefa64d0b2930ec78271a7bec2aa5c87b521a9e7771cc723f23,
    f_tool_use_id: crate::wire::WireText,
    f_content: super::NativeArray<crate::public_types::port_wire_types_c2478b2ea4a3::T_WireInput>,
    f_is_error: super::MaybeMissing<bool>,
}
#[derive(Clone)] pub struct N_WireBlock_10(std::rc::Rc<std::cell::RefCell<B_N_WireBlock_10>>);
impl N_WireBlock_10 {
    pub fn new(f_type: crate::public_types::S_d31209333652bbefa64d0b2930ec78271a7bec2aa5c87b521a9e7771cc723f23, f_tool_use_id: crate::wire::WireText, f_content: super::NativeArray<crate::public_types::port_wire_types_c2478b2ea4a3::T_WireInput>, f_is_error: super::MaybeMissing<bool>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_WireBlock_10{identity: std::rc::Rc::new(()), f_type, f_tool_use_id, f_content, f_is_error})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_type(&self)->crate::public_types::S_d31209333652bbefa64d0b2930ec78271a7bec2aa5c87b521a9e7771cc723f23{self.0.borrow().f_type.clone()}
    pub fn set_f_type(&self,value:crate::public_types::S_d31209333652bbefa64d0b2930ec78271a7bec2aa5c87b521a9e7771cc723f23){self.0.borrow_mut().f_type=value;}
    pub fn f_tool_use_id(&self)->crate::wire::WireText{self.0.borrow().f_tool_use_id.clone()}
    pub fn set_f_tool_use_id(&self,value:crate::wire::WireText){self.0.borrow_mut().f_tool_use_id=value;}
    pub fn f_content(&self)->super::NativeArray<crate::public_types::port_wire_types_c2478b2ea4a3::T_WireInput>{self.0.borrow().f_content.clone()}
    pub fn set_f_content(&self,value:super::NativeArray<crate::public_types::port_wire_types_c2478b2ea4a3::T_WireInput>){self.0.borrow_mut().f_content=value;}
    pub fn f_is_error(&self)->super::MaybeMissing<bool>{self.0.borrow().f_is_error.clone()}
    pub fn set_f_is_error(&self,value:super::MaybeMissing<bool>){self.0.borrow_mut().f_is_error=value;}
}
pub struct Z_N_WireBlock_10 {
    f_type: crate::public_types::S_d31209333652bbefa64d0b2930ec78271a7bec2aa5c87b521a9e7771cc723f23,
    f_tool_use_id: crate::wire::WireText,
    f_content: super::FrozenArray<crate::public_types::port_wire_types_c2478b2ea4a3::R_U_WireInput_0>,
    f_is_error: super::MaybeMissing<bool>,
}
impl Z_N_WireBlock_10 {
    pub fn new(f_type: crate::public_types::S_d31209333652bbefa64d0b2930ec78271a7bec2aa5c87b521a9e7771cc723f23, f_tool_use_id: crate::wire::WireText, f_content: super::FrozenArray<crate::public_types::port_wire_types_c2478b2ea4a3::R_U_WireInput_0>, f_is_error: super::MaybeMissing<bool>)->Self{Self{f_type, f_tool_use_id, f_content, f_is_error}}
    pub fn f_type(&self)->&crate::public_types::S_d31209333652bbefa64d0b2930ec78271a7bec2aa5c87b521a9e7771cc723f23{&self.f_type}
    pub fn f_tool_use_id(&self)->&crate::wire::WireText{&self.f_tool_use_id}
    pub fn f_content(&self)->&super::FrozenArray<crate::public_types::port_wire_types_c2478b2ea4a3::R_U_WireInput_0>{&self.f_content}
    pub fn f_is_error(&self)->&super::MaybeMissing<bool>{&self.f_is_error}
}

#[derive(Clone)] pub enum U_WireBlock_0 { V0(crate::public_types::port_wire_types_c2478b2ea4a3::N_WireBlock_1), V1(crate::public_types::port_wire_types_c2478b2ea4a3::N_WireBlock_2), V2(crate::public_types::port_wire_types_c2478b2ea4a3::N_WireBlock_4), V3(crate::public_types::port_wire_types_c2478b2ea4a3::N_WireBlock_6), V4(crate::public_types::port_wire_types_c2478b2ea4a3::N_WireBlock_8), V5(crate::public_types::port_wire_types_c2478b2ea4a3::N_WireBlock_9), V6(crate::public_types::port_wire_types_c2478b2ea4a3::N_WireBlock_10) }

pub type T_WireBlock = crate::public_types::port_wire_types_c2478b2ea4a3::U_WireBlock_0;

struct D_WireMessage {
    identity: std::rc::Rc<()>,
    f_role: crate::public_types::S_b2997f385e82853f24464aee939836b0ce28536cc95155c922b8efd30bc3de17,
    f_content: super::NativeArray<crate::public_types::port_wire_types_c2478b2ea4a3::T_WireBlock>,
}
#[derive(Clone)] pub struct T_WireMessage(std::rc::Rc<std::cell::RefCell<D_WireMessage>>);
impl T_WireMessage {
    pub fn new(f_role: crate::public_types::S_b2997f385e82853f24464aee939836b0ce28536cc95155c922b8efd30bc3de17, f_content: super::NativeArray<crate::public_types::port_wire_types_c2478b2ea4a3::T_WireBlock>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_WireMessage{identity: std::rc::Rc::new(()), f_role, f_content})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_role(&self)->crate::public_types::S_b2997f385e82853f24464aee939836b0ce28536cc95155c922b8efd30bc3de17{self.0.borrow().f_role.clone()}
    pub fn set_f_role(&self,value:crate::public_types::S_b2997f385e82853f24464aee939836b0ce28536cc95155c922b8efd30bc3de17){self.0.borrow_mut().f_role=value;}
    pub fn f_content(&self)->super::NativeArray<crate::public_types::port_wire_types_c2478b2ea4a3::T_WireBlock>{self.0.borrow().f_content.clone()}
    pub fn set_f_content(&self,value:super::NativeArray<crate::public_types::port_wire_types_c2478b2ea4a3::T_WireBlock>){self.0.borrow_mut().f_content=value;}
}

struct B_N_WireRequest_0 {
    identity: std::rc::Rc<()>,
    f_type: crate::public_types::S_ac13db4f00cdc32550f4cbdea04dce53c29c9a9994b7c22bc5b16111f6876dd5,
}
#[derive(Clone)] pub struct N_WireRequest_0(std::rc::Rc<std::cell::RefCell<B_N_WireRequest_0>>);
impl N_WireRequest_0 {
    pub fn new(f_type: crate::public_types::S_ac13db4f00cdc32550f4cbdea04dce53c29c9a9994b7c22bc5b16111f6876dd5)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_WireRequest_0{identity: std::rc::Rc::new(()), f_type})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_type(&self)->crate::public_types::S_ac13db4f00cdc32550f4cbdea04dce53c29c9a9994b7c22bc5b16111f6876dd5{self.0.borrow().f_type.clone()}
    pub fn set_f_type(&self,value:crate::public_types::S_ac13db4f00cdc32550f4cbdea04dce53c29c9a9994b7c22bc5b16111f6876dd5){self.0.borrow_mut().f_type=value;}
}
pub struct Z_N_WireRequest_0 {
    f_type: crate::public_types::S_ac13db4f00cdc32550f4cbdea04dce53c29c9a9994b7c22bc5b16111f6876dd5,
}
impl Z_N_WireRequest_0 {
    pub fn new(f_type: crate::public_types::S_ac13db4f00cdc32550f4cbdea04dce53c29c9a9994b7c22bc5b16111f6876dd5)->Self{Self{f_type}}
    pub fn f_type(&self)->&crate::public_types::S_ac13db4f00cdc32550f4cbdea04dce53c29c9a9994b7c22bc5b16111f6876dd5{&self.f_type}
}

struct B_N_WireRequest_1 {
    identity: std::rc::Rc<()>,
    f_effort: crate::public_types::S_f351406add2eeeecf0b8e67ff44e800d7b4eb63fb9659bb1971bee05bed0b449,
}
#[derive(Clone)] pub struct N_WireRequest_1(std::rc::Rc<std::cell::RefCell<B_N_WireRequest_1>>);
impl N_WireRequest_1 {
    pub fn new(f_effort: crate::public_types::S_f351406add2eeeecf0b8e67ff44e800d7b4eb63fb9659bb1971bee05bed0b449)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_WireRequest_1{identity: std::rc::Rc::new(()), f_effort})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_effort(&self)->crate::public_types::S_f351406add2eeeecf0b8e67ff44e800d7b4eb63fb9659bb1971bee05bed0b449{self.0.borrow().f_effort.clone()}
    pub fn set_f_effort(&self,value:crate::public_types::S_f351406add2eeeecf0b8e67ff44e800d7b4eb63fb9659bb1971bee05bed0b449){self.0.borrow_mut().f_effort=value;}
}
pub struct Z_N_WireRequest_1 {
    f_effort: crate::public_types::S_f351406add2eeeecf0b8e67ff44e800d7b4eb63fb9659bb1971bee05bed0b449,
}
impl Z_N_WireRequest_1 {
    pub fn new(f_effort: crate::public_types::S_f351406add2eeeecf0b8e67ff44e800d7b4eb63fb9659bb1971bee05bed0b449)->Self{Self{f_effort}}
    pub fn f_effort(&self)->&crate::public_types::S_f351406add2eeeecf0b8e67ff44e800d7b4eb63fb9659bb1971bee05bed0b449{&self.f_effort}
}

struct B_N_WireRequest_2 {
    identity: std::rc::Rc<()>,
    f_name: crate::wire::WireText,
    f_description: crate::wire::WireText,
    f_input_schema: super::Dictionary<super::Unknown>,
    f_defer_loading: super::MaybeMissing<crate::wire::LiteralBool<true>>,
}
#[derive(Clone)] pub struct N_WireRequest_2(std::rc::Rc<std::cell::RefCell<B_N_WireRequest_2>>);
impl N_WireRequest_2 {
    pub fn new(f_name: crate::wire::WireText, f_description: crate::wire::WireText, f_input_schema: super::Dictionary<super::Unknown>, f_defer_loading: super::MaybeMissing<crate::wire::LiteralBool<true>>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_WireRequest_2{identity: std::rc::Rc::new(()), f_name, f_description, f_input_schema, f_defer_loading})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_name(&self)->crate::wire::WireText{self.0.borrow().f_name.clone()}
    pub fn set_f_name(&self,value:crate::wire::WireText){self.0.borrow_mut().f_name=value;}
    pub fn f_description(&self)->crate::wire::WireText{self.0.borrow().f_description.clone()}
    pub fn set_f_description(&self,value:crate::wire::WireText){self.0.borrow_mut().f_description=value;}
    pub fn f_input_schema(&self)->super::Dictionary<super::Unknown>{self.0.borrow().f_input_schema.clone()}
    pub fn set_f_input_schema(&self,value:super::Dictionary<super::Unknown>){self.0.borrow_mut().f_input_schema=value;}
    pub fn f_defer_loading(&self)->super::MaybeMissing<crate::wire::LiteralBool<true>>{self.0.borrow().f_defer_loading.clone()}
    pub fn set_f_defer_loading(&self,value:super::MaybeMissing<crate::wire::LiteralBool<true>>){self.0.borrow_mut().f_defer_loading=value;}
}

struct D_WireRequest {
    identity: std::rc::Rc<()>,
    f_model: crate::wire::WireText,
    f_stream: crate::wire::LiteralBool<true>,
    f_max_tokens: f64,
    f_messages: super::NativeArray<crate::public_types::port_wire_types_c2478b2ea4a3::T_WireMessage>,
    f_system: super::MaybeMissing<crate::wire::WireText>,
    f_thinking: crate::public_types::port_wire_types_c2478b2ea4a3::N_WireRequest_0,
    f_output_config: super::MaybeMissing<crate::public_types::port_wire_types_c2478b2ea4a3::N_WireRequest_1>,
    f_temperature: super::MaybeMissing<f64>,
    f_stop_sequences: super::MaybeMissing<super::NativeArray<crate::wire::WireText>>,
    f_tools: super::MaybeMissing<super::NativeArray<crate::public_types::port_wire_types_c2478b2ea4a3::N_WireRequest_2>>,
}
#[derive(Clone)] pub struct T_WireRequest(std::rc::Rc<std::cell::RefCell<D_WireRequest>>);
impl T_WireRequest {
    pub fn new(f_model: crate::wire::WireText, f_stream: crate::wire::LiteralBool<true>, f_max_tokens: f64, f_messages: super::NativeArray<crate::public_types::port_wire_types_c2478b2ea4a3::T_WireMessage>, f_system: super::MaybeMissing<crate::wire::WireText>, f_thinking: crate::public_types::port_wire_types_c2478b2ea4a3::N_WireRequest_0, f_output_config: super::MaybeMissing<crate::public_types::port_wire_types_c2478b2ea4a3::N_WireRequest_1>, f_temperature: super::MaybeMissing<f64>, f_stop_sequences: super::MaybeMissing<super::NativeArray<crate::wire::WireText>>, f_tools: super::MaybeMissing<super::NativeArray<crate::public_types::port_wire_types_c2478b2ea4a3::N_WireRequest_2>>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_WireRequest{identity: std::rc::Rc::new(()), f_model, f_stream, f_max_tokens, f_messages, f_system, f_thinking, f_output_config, f_temperature, f_stop_sequences, f_tools})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_model(&self)->crate::wire::WireText{self.0.borrow().f_model.clone()}
    pub fn set_f_model(&self,value:crate::wire::WireText){self.0.borrow_mut().f_model=value;}
    pub fn f_stream(&self)->crate::wire::LiteralBool<true>{self.0.borrow().f_stream.clone()}
    pub fn set_f_stream(&self,value:crate::wire::LiteralBool<true>){self.0.borrow_mut().f_stream=value;}
    pub fn f_max_tokens(&self)->f64{self.0.borrow().f_max_tokens.clone()}
    pub fn set_f_max_tokens(&self,value:f64){self.0.borrow_mut().f_max_tokens=value;}
    pub fn f_messages(&self)->super::NativeArray<crate::public_types::port_wire_types_c2478b2ea4a3::T_WireMessage>{self.0.borrow().f_messages.clone()}
    pub fn set_f_messages(&self,value:super::NativeArray<crate::public_types::port_wire_types_c2478b2ea4a3::T_WireMessage>){self.0.borrow_mut().f_messages=value;}
    pub fn f_system(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_system.clone()}
    pub fn set_f_system(&self,value:super::MaybeMissing<crate::wire::WireText>){self.0.borrow_mut().f_system=value;}
    pub fn f_thinking(&self)->crate::public_types::port_wire_types_c2478b2ea4a3::N_WireRequest_0{self.0.borrow().f_thinking.clone()}
    pub fn set_f_thinking(&self,value:crate::public_types::port_wire_types_c2478b2ea4a3::N_WireRequest_0){self.0.borrow_mut().f_thinking=value;}
    pub fn f_output_config(&self)->super::MaybeMissing<crate::public_types::port_wire_types_c2478b2ea4a3::N_WireRequest_1>{self.0.borrow().f_output_config.clone()}
    pub fn set_f_output_config(&self,value:super::MaybeMissing<crate::public_types::port_wire_types_c2478b2ea4a3::N_WireRequest_1>){self.0.borrow_mut().f_output_config=value;}
    pub fn f_temperature(&self)->super::MaybeMissing<f64>{self.0.borrow().f_temperature.clone()}
    pub fn set_f_temperature(&self,value:super::MaybeMissing<f64>){self.0.borrow_mut().f_temperature=value;}
    pub fn f_stop_sequences(&self)->super::MaybeMissing<super::NativeArray<crate::wire::WireText>>{self.0.borrow().f_stop_sequences.clone()}
    pub fn set_f_stop_sequences(&self,value:super::MaybeMissing<super::NativeArray<crate::wire::WireText>>){self.0.borrow_mut().f_stop_sequences=value;}
    pub fn f_tools(&self)->super::MaybeMissing<super::NativeArray<crate::public_types::port_wire_types_c2478b2ea4a3::N_WireRequest_2>>{self.0.borrow().f_tools.clone()}
    pub fn set_f_tools(&self,value:super::MaybeMissing<super::NativeArray<crate::public_types::port_wire_types_c2478b2ea4a3::N_WireRequest_2>>){self.0.borrow_mut().f_tools=value;}
}


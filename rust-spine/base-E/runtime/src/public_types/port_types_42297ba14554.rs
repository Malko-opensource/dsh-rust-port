#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_OfficeOpenRequest {
    identity: std::rc::Rc<()>,
    f_address: crate::wire::WireText,
    f_owner: crate::brand::BrandedString<super::B_331c02e03929ebd208f9b3216d196427acb29fd7561a63cbcaa148997db2f086>,
    f_revision: f64,
    f_path: crate::wire::WireText,
}
#[derive(Clone)] pub struct T_OfficeOpenRequest(std::rc::Rc<std::cell::RefCell<D_OfficeOpenRequest>>);
impl T_OfficeOpenRequest {
    pub fn new(f_address: crate::wire::WireText, f_owner: crate::brand::BrandedString<super::B_331c02e03929ebd208f9b3216d196427acb29fd7561a63cbcaa148997db2f086>, f_revision: f64, f_path: crate::wire::WireText)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_OfficeOpenRequest{identity: std::rc::Rc::new(()), f_address, f_owner, f_revision, f_path})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_address(&self)->crate::wire::WireText{self.0.borrow().f_address.clone()}
    pub fn f_owner(&self)->crate::brand::BrandedString<super::B_331c02e03929ebd208f9b3216d196427acb29fd7561a63cbcaa148997db2f086>{self.0.borrow().f_owner.clone()}
    pub fn f_revision(&self)->f64{self.0.borrow().f_revision.clone()}
    pub fn f_path(&self)->crate::wire::WireText{self.0.borrow().f_path.clone()}
}
pub struct F_OfficeOpenRequest {
    f_address: crate::wire::WireText,
    f_owner: crate::brand::BrandedString<super::B_331c02e03929ebd208f9b3216d196427acb29fd7561a63cbcaa148997db2f086>,
    f_revision: f64,
    f_path: crate::wire::WireText,
}
impl F_OfficeOpenRequest {
    pub fn new(f_address: crate::wire::WireText, f_owner: crate::brand::BrandedString<super::B_331c02e03929ebd208f9b3216d196427acb29fd7561a63cbcaa148997db2f086>, f_revision: f64, f_path: crate::wire::WireText)->Self{Self{f_address, f_owner, f_revision, f_path}}
    pub fn f_address(&self)->&crate::wire::WireText{&self.f_address}
    pub fn f_owner(&self)->&crate::brand::BrandedString<super::B_331c02e03929ebd208f9b3216d196427acb29fd7561a63cbcaa148997db2f086>{&self.f_owner}
    pub fn f_revision(&self)->&f64{&self.f_revision}
    pub fn f_path(&self)->&crate::wire::WireText{&self.f_path}
}


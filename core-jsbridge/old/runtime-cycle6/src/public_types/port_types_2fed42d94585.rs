#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct B_N_NativeConfigSchema_1 {
    identity: std::rc::Rc<()>,
    f_text: crate::wire::WireText,
    f_type: crate::wire::WireText,
}
#[derive(Clone)] pub struct N_NativeConfigSchema_1(std::rc::Rc<std::cell::RefCell<B_N_NativeConfigSchema_1>>);
impl N_NativeConfigSchema_1 {
    pub fn new(f_text: crate::wire::WireText, f_type: crate::wire::WireText)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_NativeConfigSchema_1{identity: std::rc::Rc::new(()), f_text, f_type})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_text(&self)->crate::wire::WireText{self.0.borrow().f_text.clone()}
    pub fn set_f_text(&self,value:crate::wire::WireText){self.0.borrow_mut().f_text=value;}
    pub fn f_type(&self)->crate::wire::WireText{self.0.borrow().f_type.clone()}
    pub fn set_f_type(&self,value:crate::wire::WireText){self.0.borrow_mut().f_type=value;}
}
pub struct Z_N_NativeConfigSchema_1 {
    f_text: crate::wire::WireText,
    f_type: crate::wire::WireText,
}
impl Z_N_NativeConfigSchema_1 {
    pub fn new(f_text: crate::wire::WireText, f_type: crate::wire::WireText)->Self{Self{f_text, f_type}}
    pub fn f_text(&self)->&crate::wire::WireText{&self.f_text}
    pub fn f_type(&self)->&crate::wire::WireText{&self.f_type}
}

struct B_N_NativeConfigSchema_2 {
    identity: std::rc::Rc<()>,
    f_source: crate::wire::WireText,
    f_flags: super::MaybeMissing<crate::wire::WireText>,
}
#[derive(Clone)] pub struct N_NativeConfigSchema_2(std::rc::Rc<std::cell::RefCell<B_N_NativeConfigSchema_2>>);
impl N_NativeConfigSchema_2 {
    pub fn new(f_source: crate::wire::WireText, f_flags: super::MaybeMissing<crate::wire::WireText>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_NativeConfigSchema_2{identity: std::rc::Rc::new(()), f_source, f_flags})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_source(&self)->crate::wire::WireText{self.0.borrow().f_source.clone()}
    pub fn set_f_source(&self,value:crate::wire::WireText){self.0.borrow_mut().f_source=value;}
    pub fn f_flags(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_flags.clone()}
    pub fn set_f_flags(&self,value:super::MaybeMissing<crate::wire::WireText>){self.0.borrow_mut().f_flags=value;}
}
pub struct Z_N_NativeConfigSchema_2 {
    f_source: crate::wire::WireText,
    f_flags: super::MaybeMissing<crate::wire::WireText>,
}
impl Z_N_NativeConfigSchema_2 {
    pub fn new(f_source: crate::wire::WireText, f_flags: super::MaybeMissing<crate::wire::WireText>)->Self{Self{f_source, f_flags}}
    pub fn f_source(&self)->&crate::wire::WireText{&self.f_source}
    pub fn f_flags(&self)->&super::MaybeMissing<crate::wire::WireText>{&self.f_flags}
}

#[derive(Clone)] pub enum U_NativeConfigSchema_3 { V0(crate::wire::WireText), V1(super::Dictionary<crate::wire::WireText>) }

struct B_N_NativeConfigSchema_0 {
    identity: std::rc::Rc<()>,
    f_role: super::MaybeMissing<crate::wire::WireText>,
    f_extra: super::MaybeMissing<super::Unknown>,
    f_hidden: super::MaybeMissing<bool>,
    f_disabled: super::MaybeMissing<bool>,
    f_collapse: super::MaybeMissing<bool>,
    f_link: super::MaybeMissing<crate::wire::WireText>,
    f_comment: super::MaybeMissing<crate::wire::WireText>,
    f_badges: super::MaybeMissing<super::NativeArray<crate::public_types::port_types_2fed42d94585::N_NativeConfigSchema_1>>,
    f_required: super::MaybeMissing<bool>,
    f_volatile: super::MaybeMissing<bool>,
    f_default: super::MaybeMissing<super::Unknown>,
    f_min: super::MaybeMissing<f64>,
    f_max: super::MaybeMissing<f64>,
    f_step: super::MaybeMissing<f64>,
    f_pattern: super::MaybeMissing<crate::public_types::port_types_2fed42d94585::N_NativeConfigSchema_2>,
    f_description: super::MaybeMissing<crate::public_types::port_types_2fed42d94585::U_NativeConfigSchema_3>,
    f_loose: super::MaybeMissing<bool>,
}
#[derive(Clone)] pub struct N_NativeConfigSchema_0(std::rc::Rc<std::cell::RefCell<B_N_NativeConfigSchema_0>>);
impl N_NativeConfigSchema_0 {
    pub fn new(f_role: super::MaybeMissing<crate::wire::WireText>, f_extra: super::MaybeMissing<super::Unknown>, f_hidden: super::MaybeMissing<bool>, f_disabled: super::MaybeMissing<bool>, f_collapse: super::MaybeMissing<bool>, f_link: super::MaybeMissing<crate::wire::WireText>, f_comment: super::MaybeMissing<crate::wire::WireText>, f_badges: super::MaybeMissing<super::NativeArray<crate::public_types::port_types_2fed42d94585::N_NativeConfigSchema_1>>, f_required: super::MaybeMissing<bool>, f_volatile: super::MaybeMissing<bool>, f_default: super::MaybeMissing<super::Unknown>, f_min: super::MaybeMissing<f64>, f_max: super::MaybeMissing<f64>, f_step: super::MaybeMissing<f64>, f_pattern: super::MaybeMissing<crate::public_types::port_types_2fed42d94585::N_NativeConfigSchema_2>, f_description: super::MaybeMissing<crate::public_types::port_types_2fed42d94585::U_NativeConfigSchema_3>, f_loose: super::MaybeMissing<bool>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_NativeConfigSchema_0{identity: std::rc::Rc::new(()), f_role, f_extra, f_hidden, f_disabled, f_collapse, f_link, f_comment, f_badges, f_required, f_volatile, f_default, f_min, f_max, f_step, f_pattern, f_description, f_loose})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_role(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_role.clone()}
    pub fn set_f_role(&self,value:super::MaybeMissing<crate::wire::WireText>){self.0.borrow_mut().f_role=value;}
    pub fn f_extra(&self)->super::MaybeMissing<super::Unknown>{self.0.borrow().f_extra.clone()}
    pub fn set_f_extra(&self,value:super::MaybeMissing<super::Unknown>){self.0.borrow_mut().f_extra=value;}
    pub fn f_hidden(&self)->super::MaybeMissing<bool>{self.0.borrow().f_hidden.clone()}
    pub fn set_f_hidden(&self,value:super::MaybeMissing<bool>){self.0.borrow_mut().f_hidden=value;}
    pub fn f_disabled(&self)->super::MaybeMissing<bool>{self.0.borrow().f_disabled.clone()}
    pub fn set_f_disabled(&self,value:super::MaybeMissing<bool>){self.0.borrow_mut().f_disabled=value;}
    pub fn f_collapse(&self)->super::MaybeMissing<bool>{self.0.borrow().f_collapse.clone()}
    pub fn set_f_collapse(&self,value:super::MaybeMissing<bool>){self.0.borrow_mut().f_collapse=value;}
    pub fn f_link(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_link.clone()}
    pub fn set_f_link(&self,value:super::MaybeMissing<crate::wire::WireText>){self.0.borrow_mut().f_link=value;}
    pub fn f_comment(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_comment.clone()}
    pub fn set_f_comment(&self,value:super::MaybeMissing<crate::wire::WireText>){self.0.borrow_mut().f_comment=value;}
    pub fn f_badges(&self)->super::MaybeMissing<super::NativeArray<crate::public_types::port_types_2fed42d94585::N_NativeConfigSchema_1>>{self.0.borrow().f_badges.clone()}
    pub fn set_f_badges(&self,value:super::MaybeMissing<super::NativeArray<crate::public_types::port_types_2fed42d94585::N_NativeConfigSchema_1>>){self.0.borrow_mut().f_badges=value;}
    pub fn f_required(&self)->super::MaybeMissing<bool>{self.0.borrow().f_required.clone()}
    pub fn set_f_required(&self,value:super::MaybeMissing<bool>){self.0.borrow_mut().f_required=value;}
    pub fn f_volatile(&self)->super::MaybeMissing<bool>{self.0.borrow().f_volatile.clone()}
    pub fn set_f_volatile(&self,value:super::MaybeMissing<bool>){self.0.borrow_mut().f_volatile=value;}
    pub fn f_default(&self)->super::MaybeMissing<super::Unknown>{self.0.borrow().f_default.clone()}
    pub fn set_f_default(&self,value:super::MaybeMissing<super::Unknown>){self.0.borrow_mut().f_default=value;}
    pub fn f_min(&self)->super::MaybeMissing<f64>{self.0.borrow().f_min.clone()}
    pub fn set_f_min(&self,value:super::MaybeMissing<f64>){self.0.borrow_mut().f_min=value;}
    pub fn f_max(&self)->super::MaybeMissing<f64>{self.0.borrow().f_max.clone()}
    pub fn set_f_max(&self,value:super::MaybeMissing<f64>){self.0.borrow_mut().f_max=value;}
    pub fn f_step(&self)->super::MaybeMissing<f64>{self.0.borrow().f_step.clone()}
    pub fn set_f_step(&self,value:super::MaybeMissing<f64>){self.0.borrow_mut().f_step=value;}
    pub fn f_pattern(&self)->super::MaybeMissing<crate::public_types::port_types_2fed42d94585::N_NativeConfigSchema_2>{self.0.borrow().f_pattern.clone()}
    pub fn set_f_pattern(&self,value:super::MaybeMissing<crate::public_types::port_types_2fed42d94585::N_NativeConfigSchema_2>){self.0.borrow_mut().f_pattern=value;}
    pub fn f_description(&self)->super::MaybeMissing<crate::public_types::port_types_2fed42d94585::U_NativeConfigSchema_3>{self.0.borrow().f_description.clone()}
    pub fn set_f_description(&self,value:super::MaybeMissing<crate::public_types::port_types_2fed42d94585::U_NativeConfigSchema_3>){self.0.borrow_mut().f_description=value;}
    pub fn f_loose(&self)->super::MaybeMissing<bool>{self.0.borrow().f_loose.clone()}
    pub fn set_f_loose(&self,value:super::MaybeMissing<bool>){self.0.borrow_mut().f_loose=value;}
}

struct D_NativeConfigSchema {
    identity: std::rc::Rc<()>,
    f_type: crate::wire::WireText,
    f_meta: crate::public_types::port_types_2fed42d94585::N_NativeConfigSchema_0,
    f_dict: super::MaybeMissing<super::Dictionary<crate::public_types::port_types_2fed42d94585::T_NativeConfigSchema>>,
    f_inner: super::MaybeMissing<crate::public_types::port_types_2fed42d94585::T_NativeConfigSchema>,
    f_sKey: super::MaybeMissing<crate::public_types::port_types_2fed42d94585::T_NativeConfigSchema>,
    f_list: super::MaybeMissing<super::NativeArray<crate::public_types::port_types_2fed42d94585::T_NativeConfigSchema>>,
    f_value: super::MaybeMissing<super::Unknown>,
    f_builder: super::MaybeMissing<super::Unknown>,
}
#[derive(Clone)] pub struct T_NativeConfigSchema(std::rc::Rc<std::cell::RefCell<D_NativeConfigSchema>>);
impl T_NativeConfigSchema {
    pub fn new(f_type: crate::wire::WireText, f_meta: crate::public_types::port_types_2fed42d94585::N_NativeConfigSchema_0, f_dict: super::MaybeMissing<super::Dictionary<crate::public_types::port_types_2fed42d94585::T_NativeConfigSchema>>, f_inner: super::MaybeMissing<crate::public_types::port_types_2fed42d94585::T_NativeConfigSchema>, f_sKey: super::MaybeMissing<crate::public_types::port_types_2fed42d94585::T_NativeConfigSchema>, f_list: super::MaybeMissing<super::NativeArray<crate::public_types::port_types_2fed42d94585::T_NativeConfigSchema>>, f_value: super::MaybeMissing<super::Unknown>, f_builder: super::MaybeMissing<super::Unknown>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_NativeConfigSchema{identity: std::rc::Rc::new(()), f_type, f_meta, f_dict, f_inner, f_sKey, f_list, f_value, f_builder})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_type(&self)->crate::wire::WireText{self.0.borrow().f_type.clone()}
    pub fn set_f_type(&self,value:crate::wire::WireText){self.0.borrow_mut().f_type=value;}
    pub fn f_meta(&self)->crate::public_types::port_types_2fed42d94585::N_NativeConfigSchema_0{self.0.borrow().f_meta.clone()}
    pub fn set_f_meta(&self,value:crate::public_types::port_types_2fed42d94585::N_NativeConfigSchema_0){self.0.borrow_mut().f_meta=value;}
    pub fn f_dict(&self)->super::MaybeMissing<super::Dictionary<crate::public_types::port_types_2fed42d94585::T_NativeConfigSchema>>{self.0.borrow().f_dict.clone()}
    pub fn set_f_dict(&self,value:super::MaybeMissing<super::Dictionary<crate::public_types::port_types_2fed42d94585::T_NativeConfigSchema>>){self.0.borrow_mut().f_dict=value;}
    pub fn f_inner(&self)->super::MaybeMissing<crate::public_types::port_types_2fed42d94585::T_NativeConfigSchema>{self.0.borrow().f_inner.clone()}
    pub fn set_f_inner(&self,value:super::MaybeMissing<crate::public_types::port_types_2fed42d94585::T_NativeConfigSchema>){self.0.borrow_mut().f_inner=value;}
    pub fn f_sKey(&self)->super::MaybeMissing<crate::public_types::port_types_2fed42d94585::T_NativeConfigSchema>{self.0.borrow().f_sKey.clone()}
    pub fn set_f_sKey(&self,value:super::MaybeMissing<crate::public_types::port_types_2fed42d94585::T_NativeConfigSchema>){self.0.borrow_mut().f_sKey=value;}
    pub fn f_list(&self)->super::MaybeMissing<super::NativeArray<crate::public_types::port_types_2fed42d94585::T_NativeConfigSchema>>{self.0.borrow().f_list.clone()}
    pub fn set_f_list(&self,value:super::MaybeMissing<super::NativeArray<crate::public_types::port_types_2fed42d94585::T_NativeConfigSchema>>){self.0.borrow_mut().f_list=value;}
    pub fn f_value(&self)->super::MaybeMissing<super::Unknown>{self.0.borrow().f_value.clone()}
    pub fn set_f_value(&self,value:super::MaybeMissing<super::Unknown>){self.0.borrow_mut().f_value=value;}
    pub fn f_builder(&self)->super::MaybeMissing<super::Unknown>{self.0.borrow().f_builder.clone()}
    pub fn set_f_builder(&self,value:super::MaybeMissing<super::Unknown>){self.0.borrow_mut().f_builder=value;}
}

struct D_CollectedConfigEntry {
    identity: std::rc::Rc<()>,
    f_path: crate::wire::WireText,
    f_id: super::MaybeMissing<crate::wire::WireText>,
    f_name: super::MaybeMissing<crate::wire::WireText>,
    f_status: crate::public_types::S_cc01241fb837267e097498c5bad2efbd31cc7547473566c55e2495ea52d53585,
    f_configRef: super::MaybeMissing<crate::wire::WireText>,
    f_tree: super::MaybeMissing<crate::public_types::S_4fcf6e2a75a822963e449a80b8ec2462d668eefcc4a6173cf1bce5ae79c1b664>,
    f_native: super::MaybeMissing<crate::public_types::port_types_2fed42d94585::T_NativeConfigSchema>,
}
#[derive(Clone)] pub struct T_CollectedConfigEntry(std::rc::Rc<std::cell::RefCell<D_CollectedConfigEntry>>);
impl T_CollectedConfigEntry {
    pub fn new(f_path: crate::wire::WireText, f_id: super::MaybeMissing<crate::wire::WireText>, f_name: super::MaybeMissing<crate::wire::WireText>, f_status: crate::public_types::S_cc01241fb837267e097498c5bad2efbd31cc7547473566c55e2495ea52d53585, f_configRef: super::MaybeMissing<crate::wire::WireText>, f_tree: super::MaybeMissing<crate::public_types::S_4fcf6e2a75a822963e449a80b8ec2462d668eefcc4a6173cf1bce5ae79c1b664>, f_native: super::MaybeMissing<crate::public_types::port_types_2fed42d94585::T_NativeConfigSchema>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_CollectedConfigEntry{identity: std::rc::Rc::new(()), f_path, f_id, f_name, f_status, f_configRef, f_tree, f_native})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_path(&self)->crate::wire::WireText{self.0.borrow().f_path.clone()}
    pub fn set_f_path(&self,value:crate::wire::WireText){self.0.borrow_mut().f_path=value;}
    pub fn f_id(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_id.clone()}
    pub fn set_f_id(&self,value:super::MaybeMissing<crate::wire::WireText>){self.0.borrow_mut().f_id=value;}
    pub fn f_name(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_name.clone()}
    pub fn set_f_name(&self,value:super::MaybeMissing<crate::wire::WireText>){self.0.borrow_mut().f_name=value;}
    pub fn f_status(&self)->crate::public_types::S_cc01241fb837267e097498c5bad2efbd31cc7547473566c55e2495ea52d53585{self.0.borrow().f_status.clone()}
    pub fn set_f_status(&self,value:crate::public_types::S_cc01241fb837267e097498c5bad2efbd31cc7547473566c55e2495ea52d53585){self.0.borrow_mut().f_status=value;}
    pub fn f_configRef(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_configRef.clone()}
    pub fn set_f_configRef(&self,value:super::MaybeMissing<crate::wire::WireText>){self.0.borrow_mut().f_configRef=value;}
    pub fn f_tree(&self)->super::MaybeMissing<crate::public_types::S_4fcf6e2a75a822963e449a80b8ec2462d668eefcc4a6173cf1bce5ae79c1b664>{self.0.borrow().f_tree.clone()}
    pub fn set_f_tree(&self,value:super::MaybeMissing<crate::public_types::S_4fcf6e2a75a822963e449a80b8ec2462d668eefcc4a6173cf1bce5ae79c1b664>){self.0.borrow_mut().f_tree=value;}
    pub fn f_native(&self)->super::MaybeMissing<crate::public_types::port_types_2fed42d94585::T_NativeConfigSchema>{self.0.borrow().f_native.clone()}
    pub fn set_f_native(&self,value:super::MaybeMissing<crate::public_types::port_types_2fed42d94585::T_NativeConfigSchema>){self.0.borrow_mut().f_native=value;}
}


#![allow(non_camel_case_types,non_snake_case)]
use std::rc::Rc;
#[derive(Clone)] pub struct C_PtcInspectableValue(Rc<()>);
pub struct Realm(C_PtcInspectableValue);
impl Default for Realm { fn default()->Self { Self(C_PtcInspectableValue(Rc::new(()))) } }
impl Realm { pub fn load(&self)->C_PtcInspectableValue { self.0.clone() } }
#[derive(Clone)] pub struct T_PtcInspectableValue(Rc<Fields>);
struct Fields { class: C_PtcInspectableValue,
    f_value: super::JsonContainer,
    f_text: crate::wire::WireText,
}
#[derive(Clone)] pub enum OwnProperty {
    P_value(super::JsonContainer),
    P_text(crate::wire::WireText),
}
impl C_PtcInspectableValue {
    pub fn same_constructor(&self,other:&Self)->bool { Rc::ptr_eq(&self.0,&other.0) }
    pub fn construct(&self,arg_value:super::JsonContainer,arg_text:crate::wire::WireText)->T_PtcInspectableValue {
        T_PtcInspectableValue(Rc::new(Fields {class:self.clone(),f_value:arg_value,f_text:arg_text}))
    }
    pub fn is_instance(&self,value:&dyn std::any::Any)->bool { value.downcast_ref::<T_PtcInspectableValue>().is_some_and(|v|self.same_constructor(&v.0.class)) }
}
impl T_PtcInspectableValue {
    pub fn same_object(&self,other:&Self)->bool { Rc::ptr_eq(&self.0,&other.0) }
    pub fn constructor(&self)->C_PtcInspectableValue { self.0.class.clone() }
    pub fn is_frozen(&self)->bool { true }
    pub fn own_descriptor(&self,key:&[u16])->Option<super::FrozenDescriptor<OwnProperty>> { self.get_own(key).map(super::FrozenDescriptor) }
    pub fn own_keys(&self)->&'static [&'static [u16]] { &[&[118,97,108,117,101],&[116,101,120,116]] }
    pub fn f_value(&self)->super::JsonContainer { self.0.f_value.clone() }
    pub fn f_text(&self)->crate::wire::WireText { self.0.f_text.clone() }
    pub fn get_own(&self,key:&[u16])->Option<OwnProperty> {
        if key==&[118,97,108,117,101] { return Some(OwnProperty::P_value(self.f_value())); }
        if key==&[116,101,120,116] { return Some(OwnProperty::P_text(self.f_text())); }
        None
    }
}
pub fn import_0_403(realm:&Realm)->C_PtcInspectableValue { realm.load() }

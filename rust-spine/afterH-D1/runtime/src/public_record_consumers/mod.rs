use crate::data_values::{Object,Value};
use std::{cell::RefCell,rc::Rc};
pub(super) fn object(properties:Vec<(Vec<u16>,Value)>)->Value {
    let mut obj=Object::default();
    for (key,value) in properties {obj.set(key,value);}
    Value::Object(Rc::new(RefCell::new(obj)))
}
pub(super) fn array(elements:Vec<Value>)->Value {Value::Array(Rc::new(RefCell::new(elements)))}
pub(super) fn push(array:&Value, value:Value){if let Value::Array(elements)=array{elements.borrow_mut().push(value)}else{unreachable!("verified local array")}}

#[derive(Debug)] pub enum FlowFailure<E>{Native(Rejection),Callback(E)}
#[derive(Debug)] pub struct Rejection { pub name:&'static str, pub message:crate::wire::WireText }

pub mod port_presentation_7ceb83ecaac4;
pub mod port_presentation_84d7cba65b5a;
pub mod port_presentation_0441ac644d08;
pub mod port_presentation_a25fa38900b4;
pub mod port_codec_d646d5437fbb;
pub mod port_identity_2fe58ab20584;
pub mod port_validation_3f8381cf4fa5;
pub mod port_ids_1a45daffca95;
pub mod port_model_0cb0c690ba55;
pub mod port_script_registry_dc247f1d3c9b;
pub mod port_values_3121668a9568;
pub mod port_runtime_90b676ec33b7;
pub mod port_scripts_a4f0071cb140;
pub mod port_index_f86f1dd91fe3;
pub mod port_index_7c5717cc0ac0;
pub mod port_index_3958f5dce1bd;

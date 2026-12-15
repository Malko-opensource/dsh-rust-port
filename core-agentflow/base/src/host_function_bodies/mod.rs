#![allow(dead_code)]
pub use crate::public_types::{Dictionary, MaybeMissing, NativeArray, Unknown as Value};
pub use crate::wire::WireText;
use std::rc::Rc;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EvaluationError { OutsideDomain, NullishProperty { null: bool, key: WireText } }

pub fn record(fields: Vec<(WireText,Value)>) -> Value {
    let object = Dictionary::new();
    for (key, value) in fields { object.set(key,value); }
    Value::Object(Rc::new(object))
}
pub fn array(slots: Vec<MaybeMissing<Value>>) -> Value {
    Value::Object(Rc::new(NativeArray::new(slots)))
}
fn nullish(v:&Value)->bool { matches!(v,Value::Null|Value::Undefined) }
fn truth(v:&Value)->bool {
    match v {
        Value::Undefined|Value::Null => false, Value::Boolean(v)=>*v, Value::Number(v)=>crate::scalar_ops::truth(*v),
        Value::Text(s)=>!s.0.is_empty(), Value::BigInt(n)=>!n.parts().1.is_empty(), _=>true
    }
}
fn equal(a:&Value,b:&Value)->bool {
    if let (Value::Number(a),Value::Number(b))=(a,b){return a==b;}
    a.same_value(b)
}
fn word(s:&str)->Value { Value::Text(WireText(s.encode_utf16().collect())) }
fn type_name(v:&Value)->Value {
    word(match v {Value::Undefined=>"undefined",Value::Boolean(_)=>"boolean",Value::Number(_)=>"number",Value::Text(_)=>"string",
        Value::BigInt(_)=>"bigint",Value::Symbol(_)=>"symbol",Value::Function(_)=>"function",Value::Null|Value::Object(_)=>"object"})
}
fn text(v:Value)->Result<WireText,EvaluationError>{
    match v {Value::Text(s)=>Ok(s),Value::Undefined=>Ok(WireText("undefined".encode_utf16().collect())),
        Value::Null=>Ok(WireText("null".encode_utf16().collect())),Value::Boolean(b)=>Ok(WireText(b.to_string().encode_utf16().collect())),
        Value::Number(n)=>Ok(WireText(crate::scalar_ops::number_text(n).encode_utf16().collect())), _=>Err(EvaluationError::OutsideDomain)}
}
fn numeric(v:Value)->Result<f64,EvaluationError>{if let Value::Number(n)=v {Ok(n)} else {Err(EvaluationError::OutsideDomain)}}
fn string(v:Value)->Result<WireText,EvaluationError>{if let Value::Text(s)=v {Ok(s)} else {Err(EvaluationError::OutsideDomain)}}
fn bool_value(v:Value)->Result<bool,EvaluationError>{if let Value::Boolean(b)=v {Ok(b)} else {Err(EvaluationError::OutsideDomain)}}
fn concatenate(a:Value,b:Value)->Result<Value,EvaluationError>{
    match (a,b){
        (Value::Number(a),Value::Number(b))=>Ok(Value::Number(a+b)),
        (a,b) if matches!(a,Value::Text(_))||matches!(b,Value::Text(_))=>{
            let mut s=text(a)?;s.0.extend(text(b)?.0);Ok(Value::Text(s))
        },_=>Err(EvaluationError::OutsideDomain)
    }
}
fn index(key:&[u16])->Option<usize>{
    if key.is_empty()||key.len()>10||(key.len()>1&&key[0]==48){return None;}
    let mut n=0u32;for &c in key {let digit=c.checked_sub(48)?;if digit>9{return None;}n=n.checked_mul(10)?.checked_add(digit.into())?;}
    (n!=u32::MAX).then_some(n as usize)
}
fn get(v:Value,key:WireText)->Result<Value,EvaluationError>{
    let missing=|v:MaybeMissing<Value>|match v {MaybeMissing::Missing=>Value::Undefined,MaybeMissing::Present(v)=>v};
    let length=key.0.as_slice()==[108,101,110,103,116,104];
    match v {
        Value::Null|Value::Undefined=>Err(EvaluationError::NullishProperty{null:matches!(v,Value::Null),key}),
        Value::Object(o)=>{
            if let Some(obj)=o.downcast_ref::<Dictionary<Value>>(){return Ok(missing(obj.get_own(&key.0)));}
            if let Some(a)=o.downcast_ref::<NativeArray<Value>>(){
                if length{return Ok(Value::Number(a.slot_length() as f64));}
                let i=index(&key.0).ok_or(EvaluationError::OutsideDomain)?;return Ok(missing(a.slot(i)));
            }
            Err(EvaluationError::OutsideDomain)
        }
        Value::Text(s)=>{
            if length{return Ok(Value::Number(s.0.len() as f64));}
            let i=index(&key.0).ok_or(EvaluationError::OutsideDomain)?;
            Ok(s.0.get(i).map_or(Value::Undefined,|&u|Value::Text(WireText(vec![u]))))
        }
        _=>Err(EvaluationError::OutsideDomain)
    }
}
fn includes(v:Value,needle:Value)->Result<bool,EvaluationError>{
    match v{
        Value::Text(s)=>Ok(crate::scalar_ops::index(&s.0,&text(needle)?.0,false)>=0.0),
        Value::Object(o)=>{let a=o.downcast_ref::<NativeArray<Value>>().ok_or(EvaluationError::OutsideDomain)?;
            Ok(a.slots().into_iter().any(|slot|{
                let v=match slot{MaybeMissing::Present(v)=>v,MaybeMissing::Missing=>Value::Undefined};
                equal(&v,&needle)||matches!((&v,&needle),(Value::Number(a),Value::Number(b)) if a.is_nan()&&b.is_nan())
            }))
        }
        _=>Err(EvaluationError::OutsideDomain)
    }
}
fn array_kind(v:&Value)->Result<bool,EvaluationError>{
    match v {
        Value::Object(o) if o.is::<NativeArray<Value>>()=>Ok(true),
        Value::Object(o) if !o.is::<Dictionary<Value>>()=>Err(EvaluationError::OutsideDomain),
        _=>Ok(false)
    }
}
fn spread(fields:&mut Vec<(WireText,Value)>,v:Value)->Result<(),EvaluationError>{
    match v {
        Value::Text(s)=>{for (i,u) in s.0.into_iter().enumerate(){fields.push((WireText(i.to_string().encode_utf16().collect()),Value::Text(WireText(vec![u]))));}}
        Value::Object(o)=>{
            if let Some(a)=o.downcast_ref::<NativeArray<Value>>(){
                for (i,slot) in a.slots().into_iter().enumerate(){if let MaybeMissing::Present(v)=slot{fields.push((WireText(i.to_string().encode_utf16().collect()),v));}}
            }else if let Some(obj)=o.downcast_ref::<Dictionary<Value>>(){
                for k in obj.readonly().keys(){if let MaybeMissing::Present(v)=obj.get_own(&k.0){fields.push((k,v));}}
            }else{return Err(EvaluationError::OutsideDomain);}
        }
        Value::Function(_)=>return Err(EvaluationError::OutsideDomain),
        _=>{}
    }
    Ok(())
}
fn template(parts:Vec<WireText>)->Value {
    Value::Text(WireText(parts.into_iter().flat_map(|p|p.0).collect()))
}
pub mod port_quit_confirmation_dc8f05e149f3;
pub mod port_history_ff1738123676;
pub mod port_profile_context_79d7a32926cd;
pub mod port_catalog_b2c0c571b66a;
pub mod port_operations_9cffff01d846;
pub mod port_rpc_6e9f813b52b8;
pub mod port_runtime_74964d272f4c;
pub mod port_dispatch_035957990dc6;
pub mod port_request_header_2f330637ea66;
pub mod port_capture_be415b27c572;
pub mod port_paths_f03755383810;
pub mod port_server_form_48509ea701c9;
pub mod port_branch_name_bff289a26a8f;
pub mod port_restore_164cf4326a88;
pub mod port_review_75f04d321673;
pub mod port_schedule_3f6f6a925f72;
pub mod port_events_e4aac02416c3;
pub mod port_intake_e2313a2ac40f;
pub mod port_console_903a6acd6425;
pub mod port_debugger_8f10be7606b1;
pub mod port_heap_profiler_6e6bb72e5f4d;
pub mod port_profiler_9c6c1072c6aa;
pub mod port_runtime_3fef8f2e527a;
pub mod port_sources_a80d52679fec;
pub mod port_protocol_ece7290f6bac;
pub mod port_bridge_1d0a0786fe85;
pub mod port_debugger_113acbd33542;
pub mod port_tunnel_protocol_ef7581a6b8cd;
pub mod port_fork_ceiling_86cadf8daf5d;
pub mod port_fork_errors_261df282cb45;
pub mod port_relay_h2_idle_f78fbffca63b;
pub mod port_share_host_f9ff66bfaf43;
pub mod port_tunnel_supervision_e3098123f0fa;
pub mod port_viewer_principal_393eb96a0614;
pub mod port_viewer_channel_5b22db812a47;
pub mod port_session_363d515719be;
pub mod port_policy_978d4136bba4;
pub mod port_render_1069d9b85a4d;
pub mod port_os_e993a9b936dd;
pub mod port_path_2dc9188639bf;
pub mod port_pi_ai_119077228ebe;
pub mod port_present_714ef9db7e6d;
pub mod port_glob_c50b70bfec29;
pub mod port_grep_d706182bf5a2;
pub mod port_runtime_dc6debb91e83;
pub mod port_index_21e311567510;
pub mod port_render_d071fce0f649;
pub mod port_model_info_a6222bee1c6b;
pub mod port_replay_3172c1f11a30;
pub mod port_content_59512f341a98;
pub mod port_render_4b0048377d8f;
pub mod port_domain_451bc2d21071;
pub mod port_facts_bee9a881983b;
pub mod port_render_70c90cd1b27e;
pub mod port_render_a2cf4050084d;
pub mod port_descriptor_007842c7c647;
pub mod port_names_35ed6e0b7b8f;
pub mod port_types_3a0be6fa5b73;
pub mod port_index_878ec0e7e226;
pub mod port_principal_79c4d6cac9af;
pub mod port_remote_error_218fe623b104;
pub mod port_service_15953d7c6b60;
pub mod port_transport_3a6fe425b508;
pub mod port_index_ba7e112955e4;

// Concrete JS primitives, ordinary own data records and native sparse arrays.
// Other Rust/JS objects may pass through by identity; inspecting one requires
// its own implementation and returns OutsideDomain.
export const hostFunctionRuntime=`pub use crate::public_types::{Dictionary, MaybeMissing, NativeArray, Unknown as Value};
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
`;

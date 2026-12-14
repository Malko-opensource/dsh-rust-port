use ported_runtime::native_text_tables::{Modules,support::*};
use ported_runtime::{public_types::MaybeMissing,wire::WireText};
use std::{cell::RefCell,rc::Rc};
use serde_json::json;
fn text(s:&str)->Value {Value::Text(WireText(s.encode_utf16().collect()))}
fn main(){
let mut out=Vec::new();
{
let realm=Modules::default();
let owner=realm.port_locales_c172a6331729();
let trace=Rc::new(RefCell::new(Vec::<serde_json::Value>::new()));
let result=owner.f_deniedDisplayReason(Some(&[97,0,55296,55357,56832,57343]));
let normalized=match result {
Ok(table)=>{let entries=table.own_keys().into_iter().map(|key|match table.get(&key.0) {Ok(Value::Text(v))=>json!([key.0,v.0]),Ok(Value::Other(ported_runtime::public_types::Unknown::Undefined))=>json!([key.0,"undefined"]),_=>panic!("unexpected result")}).collect::<Vec<_>>();json!(entries)},
Err(Error::NotCallable(message))=>json!(["TypeError",message.0]),Err(Error::OutsideTextDomain)=>panic!("unexpected domain"),Err(Error::Thrown(e))=>json!(e.cause().downcast_ref::<&str>().expect("getter exception")),};
out.push(json!(["packages/experimental/auto-review/src/locales.ts","deniedDisplayReason", normalized,*trace.borrow()]));
}
{
let realm=Modules::default();
let owner=realm.port_locales_c172a6331729();
let trace=Rc::new(RefCell::new(Vec::<serde_json::Value>::new()));
let result=owner.f_deniedDisplayReason(None);
let normalized=match result {
Ok(table)=>{let entries=table.own_keys().into_iter().map(|key|match table.get(&key.0) {Ok(Value::Text(v))=>json!([key.0,v.0]),Ok(Value::Other(ported_runtime::public_types::Unknown::Undefined))=>json!([key.0,"undefined"]),_=>panic!("unexpected result")}).collect::<Vec<_>>();json!(entries)},
Err(Error::NotCallable(message))=>json!(["TypeError",message.0]),Err(Error::OutsideTextDomain)=>panic!("unexpected domain"),Err(Error::Thrown(e))=>json!(e.cause().downcast_ref::<&str>().expect("getter exception")),};
out.push(json!(["packages/experimental/auto-review/src/locales.ts","deniedDisplayReason", normalized,*trace.borrow()]));
}
{
let realm=Modules::default();
let owner=realm.port_locales_c172a6331729();
let trace=Rc::new(RefCell::new(Vec::<serde_json::Value>::new()));
let result=owner.f_deniedDisplayReason(Some(&[]));
let normalized=match result {
Ok(table)=>{let entries=table.own_keys().into_iter().map(|key|match table.get(&key.0) {Ok(Value::Text(v))=>json!([key.0,v.0]),Ok(Value::Other(ported_runtime::public_types::Unknown::Undefined))=>json!([key.0,"undefined"]),_=>panic!("unexpected result")}).collect::<Vec<_>>();json!(entries)},
Err(Error::NotCallable(message))=>json!(["TypeError",message.0]),Err(Error::OutsideTextDomain)=>panic!("unexpected domain"),Err(Error::Thrown(e))=>json!(e.cause().downcast_ref::<&str>().expect("getter exception")),};
out.push(json!(["packages/experimental/auto-review/src/locales.ts","deniedDisplayReason", normalized,*trace.borrow()]));
}
{
let realm=Modules::default();
let owner=realm.port_locales_c172a6331729();
let trace=Rc::new(RefCell::new(Vec::<serde_json::Value>::new()));
let table = owner.C_en();
let seen=trace.clone();
let original=table.clone();
let callback=Formatter::new(move |receiver,args| {seen.borrow_mut().push(json!([receiver.same_object(&original),args]));Ok(text("changed"))});
let seen=trace.clone();
let original=table.clone();
table.define_getter(&[100,101,110,105,101,100,87,105,116,104,82,101,97,115,111,110], move |receiver| {seen.borrow_mut().push(json!(receiver.same_object(&original)));Ok(Value::Formatter(callback.clone()))});
let result=owner.f_deniedDisplayReason(Some(&[97,0,55296,55357,56832,57343]));
let normalized=match result {
Ok(table)=>{let entries=table.own_keys().into_iter().map(|key|match table.get(&key.0) {Ok(Value::Text(v))=>json!([key.0,v.0]),Ok(Value::Other(ported_runtime::public_types::Unknown::Undefined))=>json!([key.0,"undefined"]),_=>panic!("unexpected result")}).collect::<Vec<_>>();json!(entries)},
Err(Error::NotCallable(message))=>json!(["TypeError",message.0]),Err(Error::OutsideTextDomain)=>panic!("unexpected domain"),Err(Error::Thrown(e))=>json!(e.cause().downcast_ref::<&str>().expect("getter exception")),};
out.push(json!(["packages/experimental/auto-review/src/locales.ts","deniedDisplayReason", normalized,*trace.borrow()]));
}
{
let realm=Modules::default();
let owner=realm.port_locales_c172a6331729();
let trace=Rc::new(RefCell::new(Vec::<serde_json::Value>::new()));
let table = owner.C_en();
let seen=trace.clone();
let original=table.clone();
let callback=Formatter::new(move |receiver,args| {seen.borrow_mut().push(json!([receiver.same_object(&original),args]));Ok(text("changed"))});
table.delete(&[100,101,110,105,101,100,87,105,116,104,82,101,97,115,111,110]);
table.set_inherited_reader(move |_,_| Ok(Value::Formatter(callback.clone())));
let result=owner.f_deniedDisplayReason(Some(&[97,0,55296,55357,56832,57343]));
let normalized=match result {
Ok(table)=>{let entries=table.own_keys().into_iter().map(|key|match table.get(&key.0) {Ok(Value::Text(v))=>json!([key.0,v.0]),Ok(Value::Other(ported_runtime::public_types::Unknown::Undefined))=>json!([key.0,"undefined"]),_=>panic!("unexpected result")}).collect::<Vec<_>>();json!(entries)},
Err(Error::NotCallable(message))=>json!(["TypeError",message.0]),Err(Error::OutsideTextDomain)=>panic!("unexpected domain"),Err(Error::Thrown(e))=>json!(e.cause().downcast_ref::<&str>().expect("getter exception")),};
out.push(json!(["packages/experimental/auto-review/src/locales.ts","deniedDisplayReason", normalized,*trace.borrow()]));
}
{
let realm=Modules::default();
let owner=realm.port_locales_c172a6331729();
let trace=Rc::new(RefCell::new(Vec::<serde_json::Value>::new()));
let table = owner.C_en();
table.set(&[100,101,110,105,101,100,87,105,116,104,82,101,97,115,111,110], text("invalid"));
let result=owner.f_deniedDisplayReason(Some(&[97,0,55296,55357,56832,57343]));
let normalized=match result {
Ok(table)=>{let entries=table.own_keys().into_iter().map(|key|match table.get(&key.0) {Ok(Value::Text(v))=>json!([key.0,v.0]),Ok(Value::Other(ported_runtime::public_types::Unknown::Undefined))=>json!([key.0,"undefined"]),_=>panic!("unexpected result")}).collect::<Vec<_>>();json!(entries)},
Err(Error::NotCallable(message))=>json!(["TypeError",message.0]),Err(Error::OutsideTextDomain)=>panic!("unexpected domain"),Err(Error::Thrown(e))=>json!(e.cause().downcast_ref::<&str>().expect("getter exception")),};
out.push(json!(["packages/experimental/auto-review/src/locales.ts","deniedDisplayReason", normalized,*trace.borrow()]));
}
{
let realm=Modules::default();
let owner=realm.port_locales_c172a6331729();
let trace=Rc::new(RefCell::new(Vec::<serde_json::Value>::new()));
let table = owner.C_en();
let seen=trace.clone();
let original=table.clone();
table.define_getter(&[100,101,110,105,101,100,87,105,116,104,82,101,97,115,111,110], move |receiver| {seen.borrow_mut().push(json!(original.same_object(receiver)));Err(Error::Thrown(ported_runtime::native_callback_exception::CallbackException::new(ported_runtime::error_classes::NativeCause::new("getter"), |_|Ok(WireText(vec![]))))) });
let result=owner.f_deniedDisplayReason(Some(&[97,0,55296,55357,56832,57343]));
let normalized=match result {
Ok(table)=>{let entries=table.own_keys().into_iter().map(|key|match table.get(&key.0) {Ok(Value::Text(v))=>json!([key.0,v.0]),Ok(Value::Other(ported_runtime::public_types::Unknown::Undefined))=>json!([key.0,"undefined"]),_=>panic!("unexpected result")}).collect::<Vec<_>>();json!(entries)},
Err(Error::NotCallable(message))=>json!(["TypeError",message.0]),Err(Error::OutsideTextDomain)=>panic!("unexpected domain"),Err(Error::Thrown(e))=>json!(e.cause().downcast_ref::<&str>().expect("getter exception")),};
out.push(json!(["packages/experimental/auto-review/src/locales.ts","deniedDisplayReason", normalized,*trace.borrow()]));
}
{
let realm=Modules::default();
let owner=realm.port_locales_c172a6331729();
let trace=Rc::new(RefCell::new(Vec::<serde_json::Value>::new()));
let table = owner.C_zh();
let seen=trace.clone();
let original=table.clone();
let callback=Formatter::new(move |receiver,args| {seen.borrow_mut().push(json!([receiver.same_object(&original),args]));Ok(text("changed"))});
let seen=trace.clone();
let original=table.clone();
table.define_getter(&[100,101,110,105,101,100,87,105,116,104,82,101,97,115,111,110], move |receiver| {seen.borrow_mut().push(json!(receiver.same_object(&original)));Ok(Value::Formatter(callback.clone()))});
let result=owner.f_deniedDisplayReason(Some(&[97,0,55296,55357,56832,57343]));
let normalized=match result {
Ok(table)=>{let entries=table.own_keys().into_iter().map(|key|match table.get(&key.0) {Ok(Value::Text(v))=>json!([key.0,v.0]),Ok(Value::Other(ported_runtime::public_types::Unknown::Undefined))=>json!([key.0,"undefined"]),_=>panic!("unexpected result")}).collect::<Vec<_>>();json!(entries)},
Err(Error::NotCallable(message))=>json!(["TypeError",message.0]),Err(Error::OutsideTextDomain)=>panic!("unexpected domain"),Err(Error::Thrown(e))=>json!(e.cause().downcast_ref::<&str>().expect("getter exception")),};
out.push(json!(["packages/experimental/auto-review/src/locales.ts","deniedDisplayReason", normalized,*trace.borrow()]));
}
{
let realm=Modules::default();
let owner=realm.port_locales_c172a6331729();
let trace=Rc::new(RefCell::new(Vec::<serde_json::Value>::new()));
let table = owner.C_zh();
let seen=trace.clone();
let original=table.clone();
let callback=Formatter::new(move |receiver,args| {seen.borrow_mut().push(json!([receiver.same_object(&original),args]));Ok(text("changed"))});
table.delete(&[100,101,110,105,101,100,87,105,116,104,82,101,97,115,111,110]);
table.set_inherited_reader(move |_,_| Ok(Value::Formatter(callback.clone())));
let result=owner.f_deniedDisplayReason(Some(&[97,0,55296,55357,56832,57343]));
let normalized=match result {
Ok(table)=>{let entries=table.own_keys().into_iter().map(|key|match table.get(&key.0) {Ok(Value::Text(v))=>json!([key.0,v.0]),Ok(Value::Other(ported_runtime::public_types::Unknown::Undefined))=>json!([key.0,"undefined"]),_=>panic!("unexpected result")}).collect::<Vec<_>>();json!(entries)},
Err(Error::NotCallable(message))=>json!(["TypeError",message.0]),Err(Error::OutsideTextDomain)=>panic!("unexpected domain"),Err(Error::Thrown(e))=>json!(e.cause().downcast_ref::<&str>().expect("getter exception")),};
out.push(json!(["packages/experimental/auto-review/src/locales.ts","deniedDisplayReason", normalized,*trace.borrow()]));
}
{
let realm=Modules::default();
let owner=realm.port_locales_c172a6331729();
let trace=Rc::new(RefCell::new(Vec::<serde_json::Value>::new()));
let table = owner.C_zh();
table.set(&[100,101,110,105,101,100,87,105,116,104,82,101,97,115,111,110], text("invalid"));
let result=owner.f_deniedDisplayReason(Some(&[97,0,55296,55357,56832,57343]));
let normalized=match result {
Ok(table)=>{let entries=table.own_keys().into_iter().map(|key|match table.get(&key.0) {Ok(Value::Text(v))=>json!([key.0,v.0]),Ok(Value::Other(ported_runtime::public_types::Unknown::Undefined))=>json!([key.0,"undefined"]),_=>panic!("unexpected result")}).collect::<Vec<_>>();json!(entries)},
Err(Error::NotCallable(message))=>json!(["TypeError",message.0]),Err(Error::OutsideTextDomain)=>panic!("unexpected domain"),Err(Error::Thrown(e))=>json!(e.cause().downcast_ref::<&str>().expect("getter exception")),};
out.push(json!(["packages/experimental/auto-review/src/locales.ts","deniedDisplayReason", normalized,*trace.borrow()]));
}
{
let realm=Modules::default();
let owner=realm.port_locales_c172a6331729();
let trace=Rc::new(RefCell::new(Vec::<serde_json::Value>::new()));
let table = owner.C_zh();
let seen=trace.clone();
let original=table.clone();
table.define_getter(&[100,101,110,105,101,100,87,105,116,104,82,101,97,115,111,110], move |receiver| {seen.borrow_mut().push(json!(original.same_object(receiver)));Err(Error::Thrown(ported_runtime::native_callback_exception::CallbackException::new(ported_runtime::error_classes::NativeCause::new("getter"), |_|Ok(WireText(vec![]))))) });
let result=owner.f_deniedDisplayReason(Some(&[97,0,55296,55357,56832,57343]));
let normalized=match result {
Ok(table)=>{let entries=table.own_keys().into_iter().map(|key|match table.get(&key.0) {Ok(Value::Text(v))=>json!([key.0,v.0]),Ok(Value::Other(ported_runtime::public_types::Unknown::Undefined))=>json!([key.0,"undefined"]),_=>panic!("unexpected result")}).collect::<Vec<_>>();json!(entries)},
Err(Error::NotCallable(message))=>json!(["TypeError",message.0]),Err(Error::OutsideTextDomain)=>panic!("unexpected domain"),Err(Error::Thrown(e))=>json!(e.cause().downcast_ref::<&str>().expect("getter exception")),};
out.push(json!(["packages/experimental/auto-review/src/locales.ts","deniedDisplayReason", normalized,*trace.borrow()]));
}
{
let realm=Modules::default();
let owner=realm.port_locales_c172a6331729();
let trace=Rc::new(RefCell::new(Vec::<serde_json::Value>::new()));
let table = owner.C_ja();
let seen=trace.clone();
let original=table.clone();
let callback=Formatter::new(move |receiver,args| {seen.borrow_mut().push(json!([receiver.same_object(&original),args]));Ok(text("changed"))});
let seen=trace.clone();
let original=table.clone();
table.define_getter(&[100,101,110,105,101,100,87,105,116,104,82,101,97,115,111,110], move |receiver| {seen.borrow_mut().push(json!(receiver.same_object(&original)));Ok(Value::Formatter(callback.clone()))});
let result=owner.f_deniedDisplayReason(Some(&[97,0,55296,55357,56832,57343]));
let normalized=match result {
Ok(table)=>{let entries=table.own_keys().into_iter().map(|key|match table.get(&key.0) {Ok(Value::Text(v))=>json!([key.0,v.0]),Ok(Value::Other(ported_runtime::public_types::Unknown::Undefined))=>json!([key.0,"undefined"]),_=>panic!("unexpected result")}).collect::<Vec<_>>();json!(entries)},
Err(Error::NotCallable(message))=>json!(["TypeError",message.0]),Err(Error::OutsideTextDomain)=>panic!("unexpected domain"),Err(Error::Thrown(e))=>json!(e.cause().downcast_ref::<&str>().expect("getter exception")),};
out.push(json!(["packages/experimental/auto-review/src/locales.ts","deniedDisplayReason", normalized,*trace.borrow()]));
}
{
let realm=Modules::default();
let owner=realm.port_locales_c172a6331729();
let trace=Rc::new(RefCell::new(Vec::<serde_json::Value>::new()));
let table = owner.C_ja();
let seen=trace.clone();
let original=table.clone();
let callback=Formatter::new(move |receiver,args| {seen.borrow_mut().push(json!([receiver.same_object(&original),args]));Ok(text("changed"))});
table.delete(&[100,101,110,105,101,100,87,105,116,104,82,101,97,115,111,110]);
table.set_inherited_reader(move |_,_| Ok(Value::Formatter(callback.clone())));
let result=owner.f_deniedDisplayReason(Some(&[97,0,55296,55357,56832,57343]));
let normalized=match result {
Ok(table)=>{let entries=table.own_keys().into_iter().map(|key|match table.get(&key.0) {Ok(Value::Text(v))=>json!([key.0,v.0]),Ok(Value::Other(ported_runtime::public_types::Unknown::Undefined))=>json!([key.0,"undefined"]),_=>panic!("unexpected result")}).collect::<Vec<_>>();json!(entries)},
Err(Error::NotCallable(message))=>json!(["TypeError",message.0]),Err(Error::OutsideTextDomain)=>panic!("unexpected domain"),Err(Error::Thrown(e))=>json!(e.cause().downcast_ref::<&str>().expect("getter exception")),};
out.push(json!(["packages/experimental/auto-review/src/locales.ts","deniedDisplayReason", normalized,*trace.borrow()]));
}
{
let realm=Modules::default();
let owner=realm.port_locales_c172a6331729();
let trace=Rc::new(RefCell::new(Vec::<serde_json::Value>::new()));
let table = owner.C_ja();
table.set(&[100,101,110,105,101,100,87,105,116,104,82,101,97,115,111,110], text("invalid"));
let result=owner.f_deniedDisplayReason(Some(&[97,0,55296,55357,56832,57343]));
let normalized=match result {
Ok(table)=>{let entries=table.own_keys().into_iter().map(|key|match table.get(&key.0) {Ok(Value::Text(v))=>json!([key.0,v.0]),Ok(Value::Other(ported_runtime::public_types::Unknown::Undefined))=>json!([key.0,"undefined"]),_=>panic!("unexpected result")}).collect::<Vec<_>>();json!(entries)},
Err(Error::NotCallable(message))=>json!(["TypeError",message.0]),Err(Error::OutsideTextDomain)=>panic!("unexpected domain"),Err(Error::Thrown(e))=>json!(e.cause().downcast_ref::<&str>().expect("getter exception")),};
out.push(json!(["packages/experimental/auto-review/src/locales.ts","deniedDisplayReason", normalized,*trace.borrow()]));
}
{
let realm=Modules::default();
let owner=realm.port_locales_c172a6331729();
let trace=Rc::new(RefCell::new(Vec::<serde_json::Value>::new()));
let table = owner.C_ja();
let seen=trace.clone();
let original=table.clone();
table.define_getter(&[100,101,110,105,101,100,87,105,116,104,82,101,97,115,111,110], move |receiver| {seen.borrow_mut().push(json!(original.same_object(receiver)));Err(Error::Thrown(ported_runtime::native_callback_exception::CallbackException::new(ported_runtime::error_classes::NativeCause::new("getter"), |_|Ok(WireText(vec![]))))) });
let result=owner.f_deniedDisplayReason(Some(&[97,0,55296,55357,56832,57343]));
let normalized=match result {
Ok(table)=>{let entries=table.own_keys().into_iter().map(|key|match table.get(&key.0) {Ok(Value::Text(v))=>json!([key.0,v.0]),Ok(Value::Other(ported_runtime::public_types::Unknown::Undefined))=>json!([key.0,"undefined"]),_=>panic!("unexpected result")}).collect::<Vec<_>>();json!(entries)},
Err(Error::NotCallable(message))=>json!(["TypeError",message.0]),Err(Error::OutsideTextDomain)=>panic!("unexpected domain"),Err(Error::Thrown(e))=>json!(e.cause().downcast_ref::<&str>().expect("getter exception")),};
out.push(json!(["packages/experimental/auto-review/src/locales.ts","deniedDisplayReason", normalized,*trace.borrow()]));
}
{
let realm=Modules::default();
let owner=realm.port_locales_c172a6331729();
let trace=Rc::new(RefCell::new(Vec::<serde_json::Value>::new()));
let table = owner.C_es();
let seen=trace.clone();
let original=table.clone();
let callback=Formatter::new(move |receiver,args| {seen.borrow_mut().push(json!([receiver.same_object(&original),args]));Ok(text("changed"))});
let seen=trace.clone();
let original=table.clone();
table.define_getter(&[100,101,110,105,101,100,87,105,116,104,82,101,97,115,111,110], move |receiver| {seen.borrow_mut().push(json!(receiver.same_object(&original)));Ok(Value::Formatter(callback.clone()))});
let result=owner.f_deniedDisplayReason(Some(&[97,0,55296,55357,56832,57343]));
let normalized=match result {
Ok(table)=>{let entries=table.own_keys().into_iter().map(|key|match table.get(&key.0) {Ok(Value::Text(v))=>json!([key.0,v.0]),Ok(Value::Other(ported_runtime::public_types::Unknown::Undefined))=>json!([key.0,"undefined"]),_=>panic!("unexpected result")}).collect::<Vec<_>>();json!(entries)},
Err(Error::NotCallable(message))=>json!(["TypeError",message.0]),Err(Error::OutsideTextDomain)=>panic!("unexpected domain"),Err(Error::Thrown(e))=>json!(e.cause().downcast_ref::<&str>().expect("getter exception")),};
out.push(json!(["packages/experimental/auto-review/src/locales.ts","deniedDisplayReason", normalized,*trace.borrow()]));
}
{
let realm=Modules::default();
let owner=realm.port_locales_c172a6331729();
let trace=Rc::new(RefCell::new(Vec::<serde_json::Value>::new()));
let table = owner.C_es();
let seen=trace.clone();
let original=table.clone();
let callback=Formatter::new(move |receiver,args| {seen.borrow_mut().push(json!([receiver.same_object(&original),args]));Ok(text("changed"))});
table.delete(&[100,101,110,105,101,100,87,105,116,104,82,101,97,115,111,110]);
table.set_inherited_reader(move |_,_| Ok(Value::Formatter(callback.clone())));
let result=owner.f_deniedDisplayReason(Some(&[97,0,55296,55357,56832,57343]));
let normalized=match result {
Ok(table)=>{let entries=table.own_keys().into_iter().map(|key|match table.get(&key.0) {Ok(Value::Text(v))=>json!([key.0,v.0]),Ok(Value::Other(ported_runtime::public_types::Unknown::Undefined))=>json!([key.0,"undefined"]),_=>panic!("unexpected result")}).collect::<Vec<_>>();json!(entries)},
Err(Error::NotCallable(message))=>json!(["TypeError",message.0]),Err(Error::OutsideTextDomain)=>panic!("unexpected domain"),Err(Error::Thrown(e))=>json!(e.cause().downcast_ref::<&str>().expect("getter exception")),};
out.push(json!(["packages/experimental/auto-review/src/locales.ts","deniedDisplayReason", normalized,*trace.borrow()]));
}
{
let realm=Modules::default();
let owner=realm.port_locales_c172a6331729();
let trace=Rc::new(RefCell::new(Vec::<serde_json::Value>::new()));
let table = owner.C_es();
table.set(&[100,101,110,105,101,100,87,105,116,104,82,101,97,115,111,110], text("invalid"));
let result=owner.f_deniedDisplayReason(Some(&[97,0,55296,55357,56832,57343]));
let normalized=match result {
Ok(table)=>{let entries=table.own_keys().into_iter().map(|key|match table.get(&key.0) {Ok(Value::Text(v))=>json!([key.0,v.0]),Ok(Value::Other(ported_runtime::public_types::Unknown::Undefined))=>json!([key.0,"undefined"]),_=>panic!("unexpected result")}).collect::<Vec<_>>();json!(entries)},
Err(Error::NotCallable(message))=>json!(["TypeError",message.0]),Err(Error::OutsideTextDomain)=>panic!("unexpected domain"),Err(Error::Thrown(e))=>json!(e.cause().downcast_ref::<&str>().expect("getter exception")),};
out.push(json!(["packages/experimental/auto-review/src/locales.ts","deniedDisplayReason", normalized,*trace.borrow()]));
}
{
let realm=Modules::default();
let owner=realm.port_locales_c172a6331729();
let trace=Rc::new(RefCell::new(Vec::<serde_json::Value>::new()));
let table = owner.C_es();
let seen=trace.clone();
let original=table.clone();
table.define_getter(&[100,101,110,105,101,100,87,105,116,104,82,101,97,115,111,110], move |receiver| {seen.borrow_mut().push(json!(original.same_object(receiver)));Err(Error::Thrown(ported_runtime::native_callback_exception::CallbackException::new(ported_runtime::error_classes::NativeCause::new("getter"), |_|Ok(WireText(vec![]))))) });
let result=owner.f_deniedDisplayReason(Some(&[97,0,55296,55357,56832,57343]));
let normalized=match result {
Ok(table)=>{let entries=table.own_keys().into_iter().map(|key|match table.get(&key.0) {Ok(Value::Text(v))=>json!([key.0,v.0]),Ok(Value::Other(ported_runtime::public_types::Unknown::Undefined))=>json!([key.0,"undefined"]),_=>panic!("unexpected result")}).collect::<Vec<_>>();json!(entries)},
Err(Error::NotCallable(message))=>json!(["TypeError",message.0]),Err(Error::OutsideTextDomain)=>panic!("unexpected domain"),Err(Error::Thrown(e))=>json!(e.cause().downcast_ref::<&str>().expect("getter exception")),};
out.push(json!(["packages/experimental/auto-review/src/locales.ts","deniedDisplayReason", normalized,*trace.borrow()]));
}
{
let realm=Modules::default();
let owner=realm.port_locales_c172a6331729();
let trace=Rc::new(RefCell::new(Vec::<serde_json::Value>::new()));
let table = owner.C_fr();
let seen=trace.clone();
let original=table.clone();
let callback=Formatter::new(move |receiver,args| {seen.borrow_mut().push(json!([receiver.same_object(&original),args]));Ok(text("changed"))});
let seen=trace.clone();
let original=table.clone();
table.define_getter(&[100,101,110,105,101,100,87,105,116,104,82,101,97,115,111,110], move |receiver| {seen.borrow_mut().push(json!(receiver.same_object(&original)));Ok(Value::Formatter(callback.clone()))});
let result=owner.f_deniedDisplayReason(Some(&[97,0,55296,55357,56832,57343]));
let normalized=match result {
Ok(table)=>{let entries=table.own_keys().into_iter().map(|key|match table.get(&key.0) {Ok(Value::Text(v))=>json!([key.0,v.0]),Ok(Value::Other(ported_runtime::public_types::Unknown::Undefined))=>json!([key.0,"undefined"]),_=>panic!("unexpected result")}).collect::<Vec<_>>();json!(entries)},
Err(Error::NotCallable(message))=>json!(["TypeError",message.0]),Err(Error::OutsideTextDomain)=>panic!("unexpected domain"),Err(Error::Thrown(e))=>json!(e.cause().downcast_ref::<&str>().expect("getter exception")),};
out.push(json!(["packages/experimental/auto-review/src/locales.ts","deniedDisplayReason", normalized,*trace.borrow()]));
}
{
let realm=Modules::default();
let owner=realm.port_locales_c172a6331729();
let trace=Rc::new(RefCell::new(Vec::<serde_json::Value>::new()));
let table = owner.C_fr();
let seen=trace.clone();
let original=table.clone();
let callback=Formatter::new(move |receiver,args| {seen.borrow_mut().push(json!([receiver.same_object(&original),args]));Ok(text("changed"))});
table.delete(&[100,101,110,105,101,100,87,105,116,104,82,101,97,115,111,110]);
table.set_inherited_reader(move |_,_| Ok(Value::Formatter(callback.clone())));
let result=owner.f_deniedDisplayReason(Some(&[97,0,55296,55357,56832,57343]));
let normalized=match result {
Ok(table)=>{let entries=table.own_keys().into_iter().map(|key|match table.get(&key.0) {Ok(Value::Text(v))=>json!([key.0,v.0]),Ok(Value::Other(ported_runtime::public_types::Unknown::Undefined))=>json!([key.0,"undefined"]),_=>panic!("unexpected result")}).collect::<Vec<_>>();json!(entries)},
Err(Error::NotCallable(message))=>json!(["TypeError",message.0]),Err(Error::OutsideTextDomain)=>panic!("unexpected domain"),Err(Error::Thrown(e))=>json!(e.cause().downcast_ref::<&str>().expect("getter exception")),};
out.push(json!(["packages/experimental/auto-review/src/locales.ts","deniedDisplayReason", normalized,*trace.borrow()]));
}
{
let realm=Modules::default();
let owner=realm.port_locales_c172a6331729();
let trace=Rc::new(RefCell::new(Vec::<serde_json::Value>::new()));
let table = owner.C_fr();
table.set(&[100,101,110,105,101,100,87,105,116,104,82,101,97,115,111,110], text("invalid"));
let result=owner.f_deniedDisplayReason(Some(&[97,0,55296,55357,56832,57343]));
let normalized=match result {
Ok(table)=>{let entries=table.own_keys().into_iter().map(|key|match table.get(&key.0) {Ok(Value::Text(v))=>json!([key.0,v.0]),Ok(Value::Other(ported_runtime::public_types::Unknown::Undefined))=>json!([key.0,"undefined"]),_=>panic!("unexpected result")}).collect::<Vec<_>>();json!(entries)},
Err(Error::NotCallable(message))=>json!(["TypeError",message.0]),Err(Error::OutsideTextDomain)=>panic!("unexpected domain"),Err(Error::Thrown(e))=>json!(e.cause().downcast_ref::<&str>().expect("getter exception")),};
out.push(json!(["packages/experimental/auto-review/src/locales.ts","deniedDisplayReason", normalized,*trace.borrow()]));
}
{
let realm=Modules::default();
let owner=realm.port_locales_c172a6331729();
let trace=Rc::new(RefCell::new(Vec::<serde_json::Value>::new()));
let table = owner.C_fr();
let seen=trace.clone();
let original=table.clone();
table.define_getter(&[100,101,110,105,101,100,87,105,116,104,82,101,97,115,111,110], move |receiver| {seen.borrow_mut().push(json!(original.same_object(receiver)));Err(Error::Thrown(ported_runtime::native_callback_exception::CallbackException::new(ported_runtime::error_classes::NativeCause::new("getter"), |_|Ok(WireText(vec![]))))) });
let result=owner.f_deniedDisplayReason(Some(&[97,0,55296,55357,56832,57343]));
let normalized=match result {
Ok(table)=>{let entries=table.own_keys().into_iter().map(|key|match table.get(&key.0) {Ok(Value::Text(v))=>json!([key.0,v.0]),Ok(Value::Other(ported_runtime::public_types::Unknown::Undefined))=>json!([key.0,"undefined"]),_=>panic!("unexpected result")}).collect::<Vec<_>>();json!(entries)},
Err(Error::NotCallable(message))=>json!(["TypeError",message.0]),Err(Error::OutsideTextDomain)=>panic!("unexpected domain"),Err(Error::Thrown(e))=>json!(e.cause().downcast_ref::<&str>().expect("getter exception")),};
out.push(json!(["packages/experimental/auto-review/src/locales.ts","deniedDisplayReason", normalized,*trace.borrow()]));
}
{
let realm=Modules::default();
let owner=realm.port_locales_c172a6331729();
let trace=Rc::new(RefCell::new(Vec::<serde_json::Value>::new()));
let table = owner.C_de();
let seen=trace.clone();
let original=table.clone();
let callback=Formatter::new(move |receiver,args| {seen.borrow_mut().push(json!([receiver.same_object(&original),args]));Ok(text("changed"))});
let seen=trace.clone();
let original=table.clone();
table.define_getter(&[100,101,110,105,101,100,87,105,116,104,82,101,97,115,111,110], move |receiver| {seen.borrow_mut().push(json!(receiver.same_object(&original)));Ok(Value::Formatter(callback.clone()))});
let result=owner.f_deniedDisplayReason(Some(&[97,0,55296,55357,56832,57343]));
let normalized=match result {
Ok(table)=>{let entries=table.own_keys().into_iter().map(|key|match table.get(&key.0) {Ok(Value::Text(v))=>json!([key.0,v.0]),Ok(Value::Other(ported_runtime::public_types::Unknown::Undefined))=>json!([key.0,"undefined"]),_=>panic!("unexpected result")}).collect::<Vec<_>>();json!(entries)},
Err(Error::NotCallable(message))=>json!(["TypeError",message.0]),Err(Error::OutsideTextDomain)=>panic!("unexpected domain"),Err(Error::Thrown(e))=>json!(e.cause().downcast_ref::<&str>().expect("getter exception")),};
out.push(json!(["packages/experimental/auto-review/src/locales.ts","deniedDisplayReason", normalized,*trace.borrow()]));
}
{
let realm=Modules::default();
let owner=realm.port_locales_c172a6331729();
let trace=Rc::new(RefCell::new(Vec::<serde_json::Value>::new()));
let table = owner.C_de();
let seen=trace.clone();
let original=table.clone();
let callback=Formatter::new(move |receiver,args| {seen.borrow_mut().push(json!([receiver.same_object(&original),args]));Ok(text("changed"))});
table.delete(&[100,101,110,105,101,100,87,105,116,104,82,101,97,115,111,110]);
table.set_inherited_reader(move |_,_| Ok(Value::Formatter(callback.clone())));
let result=owner.f_deniedDisplayReason(Some(&[97,0,55296,55357,56832,57343]));
let normalized=match result {
Ok(table)=>{let entries=table.own_keys().into_iter().map(|key|match table.get(&key.0) {Ok(Value::Text(v))=>json!([key.0,v.0]),Ok(Value::Other(ported_runtime::public_types::Unknown::Undefined))=>json!([key.0,"undefined"]),_=>panic!("unexpected result")}).collect::<Vec<_>>();json!(entries)},
Err(Error::NotCallable(message))=>json!(["TypeError",message.0]),Err(Error::OutsideTextDomain)=>panic!("unexpected domain"),Err(Error::Thrown(e))=>json!(e.cause().downcast_ref::<&str>().expect("getter exception")),};
out.push(json!(["packages/experimental/auto-review/src/locales.ts","deniedDisplayReason", normalized,*trace.borrow()]));
}
{
let realm=Modules::default();
let owner=realm.port_locales_c172a6331729();
let trace=Rc::new(RefCell::new(Vec::<serde_json::Value>::new()));
let table = owner.C_de();
table.set(&[100,101,110,105,101,100,87,105,116,104,82,101,97,115,111,110], text("invalid"));
let result=owner.f_deniedDisplayReason(Some(&[97,0,55296,55357,56832,57343]));
let normalized=match result {
Ok(table)=>{let entries=table.own_keys().into_iter().map(|key|match table.get(&key.0) {Ok(Value::Text(v))=>json!([key.0,v.0]),Ok(Value::Other(ported_runtime::public_types::Unknown::Undefined))=>json!([key.0,"undefined"]),_=>panic!("unexpected result")}).collect::<Vec<_>>();json!(entries)},
Err(Error::NotCallable(message))=>json!(["TypeError",message.0]),Err(Error::OutsideTextDomain)=>panic!("unexpected domain"),Err(Error::Thrown(e))=>json!(e.cause().downcast_ref::<&str>().expect("getter exception")),};
out.push(json!(["packages/experimental/auto-review/src/locales.ts","deniedDisplayReason", normalized,*trace.borrow()]));
}
{
let realm=Modules::default();
let owner=realm.port_locales_c172a6331729();
let trace=Rc::new(RefCell::new(Vec::<serde_json::Value>::new()));
let table = owner.C_de();
let seen=trace.clone();
let original=table.clone();
table.define_getter(&[100,101,110,105,101,100,87,105,116,104,82,101,97,115,111,110], move |receiver| {seen.borrow_mut().push(json!(original.same_object(receiver)));Err(Error::Thrown(ported_runtime::native_callback_exception::CallbackException::new(ported_runtime::error_classes::NativeCause::new("getter"), |_|Ok(WireText(vec![]))))) });
let result=owner.f_deniedDisplayReason(Some(&[97,0,55296,55357,56832,57343]));
let normalized=match result {
Ok(table)=>{let entries=table.own_keys().into_iter().map(|key|match table.get(&key.0) {Ok(Value::Text(v))=>json!([key.0,v.0]),Ok(Value::Other(ported_runtime::public_types::Unknown::Undefined))=>json!([key.0,"undefined"]),_=>panic!("unexpected result")}).collect::<Vec<_>>();json!(entries)},
Err(Error::NotCallable(message))=>json!(["TypeError",message.0]),Err(Error::OutsideTextDomain)=>panic!("unexpected domain"),Err(Error::Thrown(e))=>json!(e.cause().downcast_ref::<&str>().expect("getter exception")),};
out.push(json!(["packages/experimental/auto-review/src/locales.ts","deniedDisplayReason", normalized,*trace.borrow()]));
}
{
let realm=Modules::default();
let owner=realm.port_locales_c172a6331729();
let trace=Rc::new(RefCell::new(Vec::<serde_json::Value>::new()));
let table = owner.C_ru();
let seen=trace.clone();
let original=table.clone();
let callback=Formatter::new(move |receiver,args| {seen.borrow_mut().push(json!([receiver.same_object(&original),args]));Ok(text("changed"))});
let seen=trace.clone();
let original=table.clone();
table.define_getter(&[100,101,110,105,101,100,87,105,116,104,82,101,97,115,111,110], move |receiver| {seen.borrow_mut().push(json!(receiver.same_object(&original)));Ok(Value::Formatter(callback.clone()))});
let result=owner.f_deniedDisplayReason(Some(&[97,0,55296,55357,56832,57343]));
let normalized=match result {
Ok(table)=>{let entries=table.own_keys().into_iter().map(|key|match table.get(&key.0) {Ok(Value::Text(v))=>json!([key.0,v.0]),Ok(Value::Other(ported_runtime::public_types::Unknown::Undefined))=>json!([key.0,"undefined"]),_=>panic!("unexpected result")}).collect::<Vec<_>>();json!(entries)},
Err(Error::NotCallable(message))=>json!(["TypeError",message.0]),Err(Error::OutsideTextDomain)=>panic!("unexpected domain"),Err(Error::Thrown(e))=>json!(e.cause().downcast_ref::<&str>().expect("getter exception")),};
out.push(json!(["packages/experimental/auto-review/src/locales.ts","deniedDisplayReason", normalized,*trace.borrow()]));
}
{
let realm=Modules::default();
let owner=realm.port_locales_c172a6331729();
let trace=Rc::new(RefCell::new(Vec::<serde_json::Value>::new()));
let table = owner.C_ru();
let seen=trace.clone();
let original=table.clone();
let callback=Formatter::new(move |receiver,args| {seen.borrow_mut().push(json!([receiver.same_object(&original),args]));Ok(text("changed"))});
table.delete(&[100,101,110,105,101,100,87,105,116,104,82,101,97,115,111,110]);
table.set_inherited_reader(move |_,_| Ok(Value::Formatter(callback.clone())));
let result=owner.f_deniedDisplayReason(Some(&[97,0,55296,55357,56832,57343]));
let normalized=match result {
Ok(table)=>{let entries=table.own_keys().into_iter().map(|key|match table.get(&key.0) {Ok(Value::Text(v))=>json!([key.0,v.0]),Ok(Value::Other(ported_runtime::public_types::Unknown::Undefined))=>json!([key.0,"undefined"]),_=>panic!("unexpected result")}).collect::<Vec<_>>();json!(entries)},
Err(Error::NotCallable(message))=>json!(["TypeError",message.0]),Err(Error::OutsideTextDomain)=>panic!("unexpected domain"),Err(Error::Thrown(e))=>json!(e.cause().downcast_ref::<&str>().expect("getter exception")),};
out.push(json!(["packages/experimental/auto-review/src/locales.ts","deniedDisplayReason", normalized,*trace.borrow()]));
}
{
let realm=Modules::default();
let owner=realm.port_locales_c172a6331729();
let trace=Rc::new(RefCell::new(Vec::<serde_json::Value>::new()));
let table = owner.C_ru();
table.set(&[100,101,110,105,101,100,87,105,116,104,82,101,97,115,111,110], text("invalid"));
let result=owner.f_deniedDisplayReason(Some(&[97,0,55296,55357,56832,57343]));
let normalized=match result {
Ok(table)=>{let entries=table.own_keys().into_iter().map(|key|match table.get(&key.0) {Ok(Value::Text(v))=>json!([key.0,v.0]),Ok(Value::Other(ported_runtime::public_types::Unknown::Undefined))=>json!([key.0,"undefined"]),_=>panic!("unexpected result")}).collect::<Vec<_>>();json!(entries)},
Err(Error::NotCallable(message))=>json!(["TypeError",message.0]),Err(Error::OutsideTextDomain)=>panic!("unexpected domain"),Err(Error::Thrown(e))=>json!(e.cause().downcast_ref::<&str>().expect("getter exception")),};
out.push(json!(["packages/experimental/auto-review/src/locales.ts","deniedDisplayReason", normalized,*trace.borrow()]));
}
{
let realm=Modules::default();
let owner=realm.port_locales_c172a6331729();
let trace=Rc::new(RefCell::new(Vec::<serde_json::Value>::new()));
let table = owner.C_ru();
let seen=trace.clone();
let original=table.clone();
table.define_getter(&[100,101,110,105,101,100,87,105,116,104,82,101,97,115,111,110], move |receiver| {seen.borrow_mut().push(json!(original.same_object(receiver)));Err(Error::Thrown(ported_runtime::native_callback_exception::CallbackException::new(ported_runtime::error_classes::NativeCause::new("getter"), |_|Ok(WireText(vec![]))))) });
let result=owner.f_deniedDisplayReason(Some(&[97,0,55296,55357,56832,57343]));
let normalized=match result {
Ok(table)=>{let entries=table.own_keys().into_iter().map(|key|match table.get(&key.0) {Ok(Value::Text(v))=>json!([key.0,v.0]),Ok(Value::Other(ported_runtime::public_types::Unknown::Undefined))=>json!([key.0,"undefined"]),_=>panic!("unexpected result")}).collect::<Vec<_>>();json!(entries)},
Err(Error::NotCallable(message))=>json!(["TypeError",message.0]),Err(Error::OutsideTextDomain)=>panic!("unexpected domain"),Err(Error::Thrown(e))=>json!(e.cause().downcast_ref::<&str>().expect("getter exception")),};
out.push(json!(["packages/experimental/auto-review/src/locales.ts","deniedDisplayReason", normalized,*trace.borrow()]));
}
{
let realm=Modules::default();
let owner=realm.port_locales_c172a6331729();
let trace=Rc::new(RefCell::new(Vec::<serde_json::Value>::new()));
let table = owner.C_pt();
let seen=trace.clone();
let original=table.clone();
let callback=Formatter::new(move |receiver,args| {seen.borrow_mut().push(json!([receiver.same_object(&original),args]));Ok(text("changed"))});
let seen=trace.clone();
let original=table.clone();
table.define_getter(&[100,101,110,105,101,100,87,105,116,104,82,101,97,115,111,110], move |receiver| {seen.borrow_mut().push(json!(receiver.same_object(&original)));Ok(Value::Formatter(callback.clone()))});
let result=owner.f_deniedDisplayReason(Some(&[97,0,55296,55357,56832,57343]));
let normalized=match result {
Ok(table)=>{let entries=table.own_keys().into_iter().map(|key|match table.get(&key.0) {Ok(Value::Text(v))=>json!([key.0,v.0]),Ok(Value::Other(ported_runtime::public_types::Unknown::Undefined))=>json!([key.0,"undefined"]),_=>panic!("unexpected result")}).collect::<Vec<_>>();json!(entries)},
Err(Error::NotCallable(message))=>json!(["TypeError",message.0]),Err(Error::OutsideTextDomain)=>panic!("unexpected domain"),Err(Error::Thrown(e))=>json!(e.cause().downcast_ref::<&str>().expect("getter exception")),};
out.push(json!(["packages/experimental/auto-review/src/locales.ts","deniedDisplayReason", normalized,*trace.borrow()]));
}
{
let realm=Modules::default();
let owner=realm.port_locales_c172a6331729();
let trace=Rc::new(RefCell::new(Vec::<serde_json::Value>::new()));
let table = owner.C_pt();
let seen=trace.clone();
let original=table.clone();
let callback=Formatter::new(move |receiver,args| {seen.borrow_mut().push(json!([receiver.same_object(&original),args]));Ok(text("changed"))});
table.delete(&[100,101,110,105,101,100,87,105,116,104,82,101,97,115,111,110]);
table.set_inherited_reader(move |_,_| Ok(Value::Formatter(callback.clone())));
let result=owner.f_deniedDisplayReason(Some(&[97,0,55296,55357,56832,57343]));
let normalized=match result {
Ok(table)=>{let entries=table.own_keys().into_iter().map(|key|match table.get(&key.0) {Ok(Value::Text(v))=>json!([key.0,v.0]),Ok(Value::Other(ported_runtime::public_types::Unknown::Undefined))=>json!([key.0,"undefined"]),_=>panic!("unexpected result")}).collect::<Vec<_>>();json!(entries)},
Err(Error::NotCallable(message))=>json!(["TypeError",message.0]),Err(Error::OutsideTextDomain)=>panic!("unexpected domain"),Err(Error::Thrown(e))=>json!(e.cause().downcast_ref::<&str>().expect("getter exception")),};
out.push(json!(["packages/experimental/auto-review/src/locales.ts","deniedDisplayReason", normalized,*trace.borrow()]));
}
{
let realm=Modules::default();
let owner=realm.port_locales_c172a6331729();
let trace=Rc::new(RefCell::new(Vec::<serde_json::Value>::new()));
let table = owner.C_pt();
table.set(&[100,101,110,105,101,100,87,105,116,104,82,101,97,115,111,110], text("invalid"));
let result=owner.f_deniedDisplayReason(Some(&[97,0,55296,55357,56832,57343]));
let normalized=match result {
Ok(table)=>{let entries=table.own_keys().into_iter().map(|key|match table.get(&key.0) {Ok(Value::Text(v))=>json!([key.0,v.0]),Ok(Value::Other(ported_runtime::public_types::Unknown::Undefined))=>json!([key.0,"undefined"]),_=>panic!("unexpected result")}).collect::<Vec<_>>();json!(entries)},
Err(Error::NotCallable(message))=>json!(["TypeError",message.0]),Err(Error::OutsideTextDomain)=>panic!("unexpected domain"),Err(Error::Thrown(e))=>json!(e.cause().downcast_ref::<&str>().expect("getter exception")),};
out.push(json!(["packages/experimental/auto-review/src/locales.ts","deniedDisplayReason", normalized,*trace.borrow()]));
}
{
let realm=Modules::default();
let owner=realm.port_locales_c172a6331729();
let trace=Rc::new(RefCell::new(Vec::<serde_json::Value>::new()));
let table = owner.C_pt();
let seen=trace.clone();
let original=table.clone();
table.define_getter(&[100,101,110,105,101,100,87,105,116,104,82,101,97,115,111,110], move |receiver| {seen.borrow_mut().push(json!(original.same_object(receiver)));Err(Error::Thrown(ported_runtime::native_callback_exception::CallbackException::new(ported_runtime::error_classes::NativeCause::new("getter"), |_|Ok(WireText(vec![]))))) });
let result=owner.f_deniedDisplayReason(Some(&[97,0,55296,55357,56832,57343]));
let normalized=match result {
Ok(table)=>{let entries=table.own_keys().into_iter().map(|key|match table.get(&key.0) {Ok(Value::Text(v))=>json!([key.0,v.0]),Ok(Value::Other(ported_runtime::public_types::Unknown::Undefined))=>json!([key.0,"undefined"]),_=>panic!("unexpected result")}).collect::<Vec<_>>();json!(entries)},
Err(Error::NotCallable(message))=>json!(["TypeError",message.0]),Err(Error::OutsideTextDomain)=>panic!("unexpected domain"),Err(Error::Thrown(e))=>json!(e.cause().downcast_ref::<&str>().expect("getter exception")),};
out.push(json!(["packages/experimental/auto-review/src/locales.ts","deniedDisplayReason", normalized,*trace.borrow()]));
}
{
let realm=Modules::default();
let owner=realm.port_locales_c172a6331729();
let trace=Rc::new(RefCell::new(Vec::<serde_json::Value>::new()));
let table = owner.C_en();
let seen=trace.clone();
let original=table.clone();
let callback=Formatter::new(move |receiver,args| {seen.borrow_mut().push(json!([receiver.same_object(&original),args]));Ok(text("changed"))});
let later=owner.C_zh();
let seen=trace.clone();
later.define_getter(&[100,101,110,105,101,100,87,105,116,104,82,101,97,115,111,110],move |_| {seen.borrow_mut().push(json!("next"));Ok(text("untouched"))});
let seen=trace.clone();
table.define_getter(&[100,101,110,105,101,100,87,105,116,104,82,101,97,115,111,110],move |_| { seen.borrow_mut().push(json!("first"));later.set(&[100,101,110,105,101,100,87,105,116,104,82,101,97,115,111,110],Value::Formatter(Formatter::new(|_,_|Ok(text("new second")))));Ok(Value::Formatter(callback.clone())) });
let result=owner.f_deniedDisplayReason(Some(&[97,0,55296,55357,56832,57343]));
let normalized=match result {
Ok(table)=>{let entries=table.own_keys().into_iter().map(|key|match table.get(&key.0) {Ok(Value::Text(v))=>json!([key.0,v.0]),Ok(Value::Other(ported_runtime::public_types::Unknown::Undefined))=>json!([key.0,"undefined"]),_=>panic!("unexpected result")}).collect::<Vec<_>>();json!(entries)},
Err(Error::NotCallable(message))=>json!(["TypeError",message.0]),Err(Error::OutsideTextDomain)=>panic!("unexpected domain"),Err(Error::Thrown(e))=>json!(e.cause().downcast_ref::<&str>().expect("getter exception")),};
out.push(json!(["packages/experimental/auto-review/src/locales.ts","deniedDisplayReason", normalized,*trace.borrow()]));
}
{
let realm=Modules::default();
let owner=realm.port_locales_c172a6331729();
let trace=Rc::new(RefCell::new(Vec::<serde_json::Value>::new()));
let table = owner.C_en();
let later=owner.C_zh();
let seen=trace.clone();
later.define_getter(&[100,101,110,105,101,100,87,105,116,104,82,101,97,115,111,110],move |_| {seen.borrow_mut().push(json!("next"));Ok(text("untouched"))});
let seen=trace.clone();
table.define_getter(&[100,101,110,105,101,100,87,105,116,104,82,101,97,115,111,110],move |_| { seen.borrow_mut().push(json!("first"));Err(Error::Thrown(ported_runtime::native_callback_exception::CallbackException::new(ported_runtime::error_classes::NativeCause::new("getter"), |_| Ok(WireText(vec![]))))) });
let result=owner.f_deniedDisplayReason(Some(&[97,0,55296,55357,56832,57343]));
let normalized=match result {
Ok(table)=>{let entries=table.own_keys().into_iter().map(|key|match table.get(&key.0) {Ok(Value::Text(v))=>json!([key.0,v.0]),Ok(Value::Other(ported_runtime::public_types::Unknown::Undefined))=>json!([key.0,"undefined"]),_=>panic!("unexpected result")}).collect::<Vec<_>>();json!(entries)},
Err(Error::NotCallable(message))=>json!(["TypeError",message.0]),Err(Error::OutsideTextDomain)=>panic!("unexpected domain"),Err(Error::Thrown(e))=>json!(e.cause().downcast_ref::<&str>().expect("getter exception")),};
out.push(json!(["packages/experimental/auto-review/src/locales.ts","deniedDisplayReason", normalized,*trace.borrow()]));
}
{
let realm=Modules::default();
let owner=realm.port_locales_c172a6331729();
let trace=Rc::new(RefCell::new(Vec::<serde_json::Value>::new()));
let table = owner.C_en();
table.set(&[100,101,110,105,101,100], text("replaced"));
let result=owner.f_deniedDisplayReason(None);
let normalized=match result {
Ok(table)=>{let entries=table.own_keys().into_iter().map(|key|match table.get(&key.0) {Ok(Value::Text(v))=>json!([key.0,v.0]),Ok(Value::Other(ported_runtime::public_types::Unknown::Undefined))=>json!([key.0,"undefined"]),_=>panic!("unexpected result")}).collect::<Vec<_>>();json!(entries)},
Err(Error::NotCallable(message))=>json!(["TypeError",message.0]),Err(Error::OutsideTextDomain)=>panic!("unexpected domain"),Err(Error::Thrown(e))=>json!(e.cause().downcast_ref::<&str>().expect("getter exception")),};
out.push(json!(["packages/experimental/auto-review/src/locales.ts","deniedDisplayReason", normalized,*trace.borrow()]));
}
{
let realm=Modules::default();
let owner=realm.port_locales_27eb2230124d();
let trace=Rc::new(RefCell::new(Vec::<serde_json::Value>::new()));
let result=owner.f_text(ported_runtime::native_text_tables::port_locales_27eb2230124d::T_McpAccountKey::ALL.iter().copied().find(|v|v.as_str()=="status.checking").expect("declared key"));
let normalized=match result {
Ok(ported_runtime::public_types::port_types_7f323fe93dec::T_LocalizedText::V1(v))=>{let d=v.dictionary();let entries=d.keys().into_iter().map(|key|match d.get_own(&key.0){MaybeMissing::Present(v)=>json!([key.0,v.0]),_=>panic!("missing computed key")}).collect::<Vec<_>>();json!(entries)},
Ok(_)=>panic!("unexpected value kind"),
Err(Error::NotCallable(message))=>json!(["TypeError",message.0]),Err(Error::OutsideTextDomain)=>panic!("unexpected domain"),Err(Error::Thrown(e))=>json!(e.cause().downcast_ref::<&str>().expect("getter exception")),};
out.push(json!(["packages/mcp/mcp-account/src/locales.ts","text", normalized,*trace.borrow()]));
}
{
let realm=Modules::default();
let owner=realm.port_locales_27eb2230124d();
let trace=Rc::new(RefCell::new(Vec::<serde_json::Value>::new()));
let result=owner.f_text(ported_runtime::native_text_tables::port_locales_27eb2230124d::T_McpAccountKey::ALL.iter().copied().find(|v|v.as_str()=="status.disconnected").expect("declared key"));
let normalized=match result {
Ok(ported_runtime::public_types::port_types_7f323fe93dec::T_LocalizedText::V1(v))=>{let d=v.dictionary();let entries=d.keys().into_iter().map(|key|match d.get_own(&key.0){MaybeMissing::Present(v)=>json!([key.0,v.0]),_=>panic!("missing computed key")}).collect::<Vec<_>>();json!(entries)},
Ok(_)=>panic!("unexpected value kind"),
Err(Error::NotCallable(message))=>json!(["TypeError",message.0]),Err(Error::OutsideTextDomain)=>panic!("unexpected domain"),Err(Error::Thrown(e))=>json!(e.cause().downcast_ref::<&str>().expect("getter exception")),};
out.push(json!(["packages/mcp/mcp-account/src/locales.ts","text", normalized,*trace.borrow()]));
}
{
let realm=Modules::default();
let owner=realm.port_locales_27eb2230124d();
let trace=Rc::new(RefCell::new(Vec::<serde_json::Value>::new()));
let result=owner.f_text(ported_runtime::native_text_tables::port_locales_27eb2230124d::T_McpAccountKey::ALL.iter().copied().find(|v|v.as_str()=="status.waiting-browser").expect("declared key"));
let normalized=match result {
Ok(ported_runtime::public_types::port_types_7f323fe93dec::T_LocalizedText::V1(v))=>{let d=v.dictionary();let entries=d.keys().into_iter().map(|key|match d.get_own(&key.0){MaybeMissing::Present(v)=>json!([key.0,v.0]),_=>panic!("missing computed key")}).collect::<Vec<_>>();json!(entries)},
Ok(_)=>panic!("unexpected value kind"),
Err(Error::NotCallable(message))=>json!(["TypeError",message.0]),Err(Error::OutsideTextDomain)=>panic!("unexpected domain"),Err(Error::Thrown(e))=>json!(e.cause().downcast_ref::<&str>().expect("getter exception")),};
out.push(json!(["packages/mcp/mcp-account/src/locales.ts","text", normalized,*trace.borrow()]));
}
{
let realm=Modules::default();
let owner=realm.port_locales_27eb2230124d();
let trace=Rc::new(RefCell::new(Vec::<serde_json::Value>::new()));
let result=owner.f_text(ported_runtime::native_text_tables::port_locales_27eb2230124d::T_McpAccountKey::ALL.iter().copied().find(|v|v.as_str()=="status.authorizing").expect("declared key"));
let normalized=match result {
Ok(ported_runtime::public_types::port_types_7f323fe93dec::T_LocalizedText::V1(v))=>{let d=v.dictionary();let entries=d.keys().into_iter().map(|key|match d.get_own(&key.0){MaybeMissing::Present(v)=>json!([key.0,v.0]),_=>panic!("missing computed key")}).collect::<Vec<_>>();json!(entries)},
Ok(_)=>panic!("unexpected value kind"),
Err(Error::NotCallable(message))=>json!(["TypeError",message.0]),Err(Error::OutsideTextDomain)=>panic!("unexpected domain"),Err(Error::Thrown(e))=>json!(e.cause().downcast_ref::<&str>().expect("getter exception")),};
out.push(json!(["packages/mcp/mcp-account/src/locales.ts","text", normalized,*trace.borrow()]));
}
{
let realm=Modules::default();
let owner=realm.port_locales_27eb2230124d();
let trace=Rc::new(RefCell::new(Vec::<serde_json::Value>::new()));
let result=owner.f_text(ported_runtime::native_text_tables::port_locales_27eb2230124d::T_McpAccountKey::ALL.iter().copied().find(|v|v.as_str()=="status.connecting").expect("declared key"));
let normalized=match result {
Ok(ported_runtime::public_types::port_types_7f323fe93dec::T_LocalizedText::V1(v))=>{let d=v.dictionary();let entries=d.keys().into_iter().map(|key|match d.get_own(&key.0){MaybeMissing::Present(v)=>json!([key.0,v.0]),_=>panic!("missing computed key")}).collect::<Vec<_>>();json!(entries)},
Ok(_)=>panic!("unexpected value kind"),
Err(Error::NotCallable(message))=>json!(["TypeError",message.0]),Err(Error::OutsideTextDomain)=>panic!("unexpected domain"),Err(Error::Thrown(e))=>json!(e.cause().downcast_ref::<&str>().expect("getter exception")),};
out.push(json!(["packages/mcp/mcp-account/src/locales.ts","text", normalized,*trace.borrow()]));
}
{
let realm=Modules::default();
let owner=realm.port_locales_27eb2230124d();
let trace=Rc::new(RefCell::new(Vec::<serde_json::Value>::new()));
let result=owner.f_text(ported_runtime::native_text_tables::port_locales_27eb2230124d::T_McpAccountKey::ALL.iter().copied().find(|v|v.as_str()=="status.connected").expect("declared key"));
let normalized=match result {
Ok(ported_runtime::public_types::port_types_7f323fe93dec::T_LocalizedText::V1(v))=>{let d=v.dictionary();let entries=d.keys().into_iter().map(|key|match d.get_own(&key.0){MaybeMissing::Present(v)=>json!([key.0,v.0]),_=>panic!("missing computed key")}).collect::<Vec<_>>();json!(entries)},
Ok(_)=>panic!("unexpected value kind"),
Err(Error::NotCallable(message))=>json!(["TypeError",message.0]),Err(Error::OutsideTextDomain)=>panic!("unexpected domain"),Err(Error::Thrown(e))=>json!(e.cause().downcast_ref::<&str>().expect("getter exception")),};
out.push(json!(["packages/mcp/mcp-account/src/locales.ts","text", normalized,*trace.borrow()]));
}
{
let realm=Modules::default();
let owner=realm.port_locales_27eb2230124d();
let trace=Rc::new(RefCell::new(Vec::<serde_json::Value>::new()));
let result=owner.f_text(ported_runtime::native_text_tables::port_locales_27eb2230124d::T_McpAccountKey::ALL.iter().copied().find(|v|v.as_str()=="status.reconnect").expect("declared key"));
let normalized=match result {
Ok(ported_runtime::public_types::port_types_7f323fe93dec::T_LocalizedText::V1(v))=>{let d=v.dictionary();let entries=d.keys().into_iter().map(|key|match d.get_own(&key.0){MaybeMissing::Present(v)=>json!([key.0,v.0]),_=>panic!("missing computed key")}).collect::<Vec<_>>();json!(entries)},
Ok(_)=>panic!("unexpected value kind"),
Err(Error::NotCallable(message))=>json!(["TypeError",message.0]),Err(Error::OutsideTextDomain)=>panic!("unexpected domain"),Err(Error::Thrown(e))=>json!(e.cause().downcast_ref::<&str>().expect("getter exception")),};
out.push(json!(["packages/mcp/mcp-account/src/locales.ts","text", normalized,*trace.borrow()]));
}
{
let realm=Modules::default();
let owner=realm.port_locales_27eb2230124d();
let trace=Rc::new(RefCell::new(Vec::<serde_json::Value>::new()));
let result=owner.f_text(ported_runtime::native_text_tables::port_locales_27eb2230124d::T_McpAccountKey::ALL.iter().copied().find(|v|v.as_str()=="status.unavailable").expect("declared key"));
let normalized=match result {
Ok(ported_runtime::public_types::port_types_7f323fe93dec::T_LocalizedText::V1(v))=>{let d=v.dictionary();let entries=d.keys().into_iter().map(|key|match d.get_own(&key.0){MaybeMissing::Present(v)=>json!([key.0,v.0]),_=>panic!("missing computed key")}).collect::<Vec<_>>();json!(entries)},
Ok(_)=>panic!("unexpected value kind"),
Err(Error::NotCallable(message))=>json!(["TypeError",message.0]),Err(Error::OutsideTextDomain)=>panic!("unexpected domain"),Err(Error::Thrown(e))=>json!(e.cause().downcast_ref::<&str>().expect("getter exception")),};
out.push(json!(["packages/mcp/mcp-account/src/locales.ts","text", normalized,*trace.borrow()]));
}
{
let realm=Modules::default();
let owner=realm.port_locales_27eb2230124d();
let trace=Rc::new(RefCell::new(Vec::<serde_json::Value>::new()));
let result=owner.f_text(ported_runtime::native_text_tables::port_locales_27eb2230124d::T_McpAccountKey::ALL.iter().copied().find(|v|v.as_str()=="detail.reconnect.expired").expect("declared key"));
let normalized=match result {
Ok(ported_runtime::public_types::port_types_7f323fe93dec::T_LocalizedText::V1(v))=>{let d=v.dictionary();let entries=d.keys().into_iter().map(|key|match d.get_own(&key.0){MaybeMissing::Present(v)=>json!([key.0,v.0]),_=>panic!("missing computed key")}).collect::<Vec<_>>();json!(entries)},
Ok(_)=>panic!("unexpected value kind"),
Err(Error::NotCallable(message))=>json!(["TypeError",message.0]),Err(Error::OutsideTextDomain)=>panic!("unexpected domain"),Err(Error::Thrown(e))=>json!(e.cause().downcast_ref::<&str>().expect("getter exception")),};
out.push(json!(["packages/mcp/mcp-account/src/locales.ts","text", normalized,*trace.borrow()]));
}
{
let realm=Modules::default();
let owner=realm.port_locales_27eb2230124d();
let trace=Rc::new(RefCell::new(Vec::<serde_json::Value>::new()));
let result=owner.f_text(ported_runtime::native_text_tables::port_locales_27eb2230124d::T_McpAccountKey::ALL.iter().copied().find(|v|v.as_str()=="detail.reconnect.binding").expect("declared key"));
let normalized=match result {
Ok(ported_runtime::public_types::port_types_7f323fe93dec::T_LocalizedText::V1(v))=>{let d=v.dictionary();let entries=d.keys().into_iter().map(|key|match d.get_own(&key.0){MaybeMissing::Present(v)=>json!([key.0,v.0]),_=>panic!("missing computed key")}).collect::<Vec<_>>();json!(entries)},
Ok(_)=>panic!("unexpected value kind"),
Err(Error::NotCallable(message))=>json!(["TypeError",message.0]),Err(Error::OutsideTextDomain)=>panic!("unexpected domain"),Err(Error::Thrown(e))=>json!(e.cause().downcast_ref::<&str>().expect("getter exception")),};
out.push(json!(["packages/mcp/mcp-account/src/locales.ts","text", normalized,*trace.borrow()]));
}
{
let realm=Modules::default();
let owner=realm.port_locales_27eb2230124d();
let trace=Rc::new(RefCell::new(Vec::<serde_json::Value>::new()));
let result=owner.f_text(ported_runtime::native_text_tables::port_locales_27eb2230124d::T_McpAccountKey::ALL.iter().copied().find(|v|v.as_str()=="detail.unavailable").expect("declared key"));
let normalized=match result {
Ok(ported_runtime::public_types::port_types_7f323fe93dec::T_LocalizedText::V1(v))=>{let d=v.dictionary();let entries=d.keys().into_iter().map(|key|match d.get_own(&key.0){MaybeMissing::Present(v)=>json!([key.0,v.0]),_=>panic!("missing computed key")}).collect::<Vec<_>>();json!(entries)},
Ok(_)=>panic!("unexpected value kind"),
Err(Error::NotCallable(message))=>json!(["TypeError",message.0]),Err(Error::OutsideTextDomain)=>panic!("unexpected domain"),Err(Error::Thrown(e))=>json!(e.cause().downcast_ref::<&str>().expect("getter exception")),};
out.push(json!(["packages/mcp/mcp-account/src/locales.ts","text", normalized,*trace.borrow()]));
}
{
let realm=Modules::default();
let owner=realm.port_locales_27eb2230124d();
let trace=Rc::new(RefCell::new(Vec::<serde_json::Value>::new()));
let result=owner.f_text(ported_runtime::native_text_tables::port_locales_27eb2230124d::T_McpAccountKey::ALL.iter().copied().find(|v|v.as_str()=="hostBrowser").expect("declared key"));
let normalized=match result {
Ok(ported_runtime::public_types::port_types_7f323fe93dec::T_LocalizedText::V1(v))=>{let d=v.dictionary();let entries=d.keys().into_iter().map(|key|match d.get_own(&key.0){MaybeMissing::Present(v)=>json!([key.0,v.0]),_=>panic!("missing computed key")}).collect::<Vec<_>>();json!(entries)},
Ok(_)=>panic!("unexpected value kind"),
Err(Error::NotCallable(message))=>json!(["TypeError",message.0]),Err(Error::OutsideTextDomain)=>panic!("unexpected domain"),Err(Error::Thrown(e))=>json!(e.cause().downcast_ref::<&str>().expect("getter exception")),};
out.push(json!(["packages/mcp/mcp-account/src/locales.ts","text", normalized,*trace.borrow()]));
}
{
let realm=Modules::default();
let owner=realm.port_locales_27eb2230124d();
let trace=Rc::new(RefCell::new(Vec::<serde_json::Value>::new()));
let result=owner.f_text(ported_runtime::native_text_tables::port_locales_27eb2230124d::T_McpAccountKey::ALL.iter().copied().find(|v|v.as_str()=="failed").expect("declared key"));
let normalized=match result {
Ok(ported_runtime::public_types::port_types_7f323fe93dec::T_LocalizedText::V1(v))=>{let d=v.dictionary();let entries=d.keys().into_iter().map(|key|match d.get_own(&key.0){MaybeMissing::Present(v)=>json!([key.0,v.0]),_=>panic!("missing computed key")}).collect::<Vec<_>>();json!(entries)},
Ok(_)=>panic!("unexpected value kind"),
Err(Error::NotCallable(message))=>json!(["TypeError",message.0]),Err(Error::OutsideTextDomain)=>panic!("unexpected domain"),Err(Error::Thrown(e))=>json!(e.cause().downcast_ref::<&str>().expect("getter exception")),};
out.push(json!(["packages/mcp/mcp-account/src/locales.ts","text", normalized,*trace.borrow()]));
}
{
let realm=Modules::default();
let owner=realm.port_locales_27eb2230124d();
let trace=Rc::new(RefCell::new(Vec::<serde_json::Value>::new()));
let result=owner.f_text(ported_runtime::native_text_tables::port_locales_27eb2230124d::T_McpAccountKey::ALL.iter().copied().find(|v|v.as_str()=="action.reconnect").expect("declared key"));
let normalized=match result {
Ok(ported_runtime::public_types::port_types_7f323fe93dec::T_LocalizedText::V1(v))=>{let d=v.dictionary();let entries=d.keys().into_iter().map(|key|match d.get_own(&key.0){MaybeMissing::Present(v)=>json!([key.0,v.0]),_=>panic!("missing computed key")}).collect::<Vec<_>>();json!(entries)},
Ok(_)=>panic!("unexpected value kind"),
Err(Error::NotCallable(message))=>json!(["TypeError",message.0]),Err(Error::OutsideTextDomain)=>panic!("unexpected domain"),Err(Error::Thrown(e))=>json!(e.cause().downcast_ref::<&str>().expect("getter exception")),};
out.push(json!(["packages/mcp/mcp-account/src/locales.ts","text", normalized,*trace.borrow()]));
}
{
let realm=Modules::default();
let owner=realm.port_locales_27eb2230124d();
let trace=Rc::new(RefCell::new(Vec::<serde_json::Value>::new()));
let result=owner.f_text(ported_runtime::native_text_tables::port_locales_27eb2230124d::T_McpAccountKey::ALL.iter().copied().find(|v|v.as_str()=="action.open").expect("declared key"));
let normalized=match result {
Ok(ported_runtime::public_types::port_types_7f323fe93dec::T_LocalizedText::V1(v))=>{let d=v.dictionary();let entries=d.keys().into_iter().map(|key|match d.get_own(&key.0){MaybeMissing::Present(v)=>json!([key.0,v.0]),_=>panic!("missing computed key")}).collect::<Vec<_>>();json!(entries)},
Ok(_)=>panic!("unexpected value kind"),
Err(Error::NotCallable(message))=>json!(["TypeError",message.0]),Err(Error::OutsideTextDomain)=>panic!("unexpected domain"),Err(Error::Thrown(e))=>json!(e.cause().downcast_ref::<&str>().expect("getter exception")),};
out.push(json!(["packages/mcp/mcp-account/src/locales.ts","text", normalized,*trace.borrow()]));
}
{
let realm=Modules::default();
let owner=realm.port_locales_27eb2230124d();
let trace=Rc::new(RefCell::new(Vec::<serde_json::Value>::new()));
let result=owner.f_text(ported_runtime::native_text_tables::port_locales_27eb2230124d::T_McpAccountKey::ALL.iter().copied().find(|v|v.as_str()=="action.cancel").expect("declared key"));
let normalized=match result {
Ok(ported_runtime::public_types::port_types_7f323fe93dec::T_LocalizedText::V1(v))=>{let d=v.dictionary();let entries=d.keys().into_iter().map(|key|match d.get_own(&key.0){MaybeMissing::Present(v)=>json!([key.0,v.0]),_=>panic!("missing computed key")}).collect::<Vec<_>>();json!(entries)},
Ok(_)=>panic!("unexpected value kind"),
Err(Error::NotCallable(message))=>json!(["TypeError",message.0]),Err(Error::OutsideTextDomain)=>panic!("unexpected domain"),Err(Error::Thrown(e))=>json!(e.cause().downcast_ref::<&str>().expect("getter exception")),};
out.push(json!(["packages/mcp/mcp-account/src/locales.ts","text", normalized,*trace.borrow()]));
}
{
let realm=Modules::default();
let owner=realm.port_locales_27eb2230124d();
let trace=Rc::new(RefCell::new(Vec::<serde_json::Value>::new()));
let result=owner.f_text(ported_runtime::native_text_tables::port_locales_27eb2230124d::T_McpAccountKey::ALL.iter().copied().find(|v|v.as_str()=="action.signOut").expect("declared key"));
let normalized=match result {
Ok(ported_runtime::public_types::port_types_7f323fe93dec::T_LocalizedText::V1(v))=>{let d=v.dictionary();let entries=d.keys().into_iter().map(|key|match d.get_own(&key.0){MaybeMissing::Present(v)=>json!([key.0,v.0]),_=>panic!("missing computed key")}).collect::<Vec<_>>();json!(entries)},
Ok(_)=>panic!("unexpected value kind"),
Err(Error::NotCallable(message))=>json!(["TypeError",message.0]),Err(Error::OutsideTextDomain)=>panic!("unexpected domain"),Err(Error::Thrown(e))=>json!(e.cause().downcast_ref::<&str>().expect("getter exception")),};
out.push(json!(["packages/mcp/mcp-account/src/locales.ts","text", normalized,*trace.borrow()]));
}
{
let realm=Modules::default();
let owner=realm.port_locales_27eb2230124d();
let trace=Rc::new(RefCell::new(Vec::<serde_json::Value>::new()));
let result=owner.f_text(ported_runtime::native_text_tables::port_locales_27eb2230124d::T_McpAccountKey::ALL.iter().copied().find(|v|v.as_str()=="action.reauthorize").expect("declared key"));
let normalized=match result {
Ok(ported_runtime::public_types::port_types_7f323fe93dec::T_LocalizedText::V1(v))=>{let d=v.dictionary();let entries=d.keys().into_iter().map(|key|match d.get_own(&key.0){MaybeMissing::Present(v)=>json!([key.0,v.0]),_=>panic!("missing computed key")}).collect::<Vec<_>>();json!(entries)},
Ok(_)=>panic!("unexpected value kind"),
Err(Error::NotCallable(message))=>json!(["TypeError",message.0]),Err(Error::OutsideTextDomain)=>panic!("unexpected domain"),Err(Error::Thrown(e))=>json!(e.cause().downcast_ref::<&str>().expect("getter exception")),};
out.push(json!(["packages/mcp/mcp-account/src/locales.ts","text", normalized,*trace.borrow()]));
}
{
let realm=Modules::default();
let owner=realm.port_locales_27eb2230124d();
let trace=Rc::new(RefCell::new(Vec::<serde_json::Value>::new()));
let result=owner.f_text(ported_runtime::native_text_tables::port_locales_27eb2230124d::T_McpAccountKey::ALL.iter().copied().find(|v|v.as_str()=="action.retry").expect("declared key"));
let normalized=match result {
Ok(ported_runtime::public_types::port_types_7f323fe93dec::T_LocalizedText::V1(v))=>{let d=v.dictionary();let entries=d.keys().into_iter().map(|key|match d.get_own(&key.0){MaybeMissing::Present(v)=>json!([key.0,v.0]),_=>panic!("missing computed key")}).collect::<Vec<_>>();json!(entries)},
Ok(_)=>panic!("unexpected value kind"),
Err(Error::NotCallable(message))=>json!(["TypeError",message.0]),Err(Error::OutsideTextDomain)=>panic!("unexpected domain"),Err(Error::Thrown(e))=>json!(e.cause().downcast_ref::<&str>().expect("getter exception")),};
out.push(json!(["packages/mcp/mcp-account/src/locales.ts","text", normalized,*trace.borrow()]));
}
{
let realm=Modules::default();
let owner=realm.port_locales_27eb2230124d();
let trace=Rc::new(RefCell::new(Vec::<serde_json::Value>::new()));
let result=owner.f_text(ported_runtime::native_text_tables::port_locales_27eb2230124d::T_McpAccountKey::ALL.iter().copied().find(|v|v.as_str()=="badge.connected").expect("declared key"));
let normalized=match result {
Ok(ported_runtime::public_types::port_types_7f323fe93dec::T_LocalizedText::V1(v))=>{let d=v.dictionary();let entries=d.keys().into_iter().map(|key|match d.get_own(&key.0){MaybeMissing::Present(v)=>json!([key.0,v.0]),_=>panic!("missing computed key")}).collect::<Vec<_>>();json!(entries)},
Ok(_)=>panic!("unexpected value kind"),
Err(Error::NotCallable(message))=>json!(["TypeError",message.0]),Err(Error::OutsideTextDomain)=>panic!("unexpected domain"),Err(Error::Thrown(e))=>json!(e.cause().downcast_ref::<&str>().expect("getter exception")),};
out.push(json!(["packages/mcp/mcp-account/src/locales.ts","text", normalized,*trace.borrow()]));
}
{
let realm=Modules::default();
let owner=realm.port_locales_27eb2230124d();
let trace=Rc::new(RefCell::new(Vec::<serde_json::Value>::new()));
let result=owner.f_text(ported_runtime::native_text_tables::port_locales_27eb2230124d::T_McpAccountKey::ALL.iter().copied().find(|v|v.as_str()=="badge.disconnected").expect("declared key"));
let normalized=match result {
Ok(ported_runtime::public_types::port_types_7f323fe93dec::T_LocalizedText::V1(v))=>{let d=v.dictionary();let entries=d.keys().into_iter().map(|key|match d.get_own(&key.0){MaybeMissing::Present(v)=>json!([key.0,v.0]),_=>panic!("missing computed key")}).collect::<Vec<_>>();json!(entries)},
Ok(_)=>panic!("unexpected value kind"),
Err(Error::NotCallable(message))=>json!(["TypeError",message.0]),Err(Error::OutsideTextDomain)=>panic!("unexpected domain"),Err(Error::Thrown(e))=>json!(e.cause().downcast_ref::<&str>().expect("getter exception")),};
out.push(json!(["packages/mcp/mcp-account/src/locales.ts","text", normalized,*trace.borrow()]));
}
{
let realm=Modules::default();
let owner=realm.port_locales_27eb2230124d();
let trace=Rc::new(RefCell::new(Vec::<serde_json::Value>::new()));
let result=owner.f_text(ported_runtime::native_text_tables::port_locales_27eb2230124d::T_McpAccountKey::ALL.iter().copied().find(|v|v.as_str()=="badge.reconnect").expect("declared key"));
let normalized=match result {
Ok(ported_runtime::public_types::port_types_7f323fe93dec::T_LocalizedText::V1(v))=>{let d=v.dictionary();let entries=d.keys().into_iter().map(|key|match d.get_own(&key.0){MaybeMissing::Present(v)=>json!([key.0,v.0]),_=>panic!("missing computed key")}).collect::<Vec<_>>();json!(entries)},
Ok(_)=>panic!("unexpected value kind"),
Err(Error::NotCallable(message))=>json!(["TypeError",message.0]),Err(Error::OutsideTextDomain)=>panic!("unexpected domain"),Err(Error::Thrown(e))=>json!(e.cause().downcast_ref::<&str>().expect("getter exception")),};
out.push(json!(["packages/mcp/mcp-account/src/locales.ts","text", normalized,*trace.borrow()]));
}
{
let realm=Modules::default();
let owner=realm.port_locales_27eb2230124d();
let trace=Rc::new(RefCell::new(Vec::<serde_json::Value>::new()));
let result=owner.f_text(ported_runtime::native_text_tables::port_locales_27eb2230124d::T_McpAccountKey::ALL.iter().copied().find(|v|v.as_str()=="badge.unavailable").expect("declared key"));
let normalized=match result {
Ok(ported_runtime::public_types::port_types_7f323fe93dec::T_LocalizedText::V1(v))=>{let d=v.dictionary();let entries=d.keys().into_iter().map(|key|match d.get_own(&key.0){MaybeMissing::Present(v)=>json!([key.0,v.0]),_=>panic!("missing computed key")}).collect::<Vec<_>>();json!(entries)},
Ok(_)=>panic!("unexpected value kind"),
Err(Error::NotCallable(message))=>json!(["TypeError",message.0]),Err(Error::OutsideTextDomain)=>panic!("unexpected domain"),Err(Error::Thrown(e))=>json!(e.cause().downcast_ref::<&str>().expect("getter exception")),};
out.push(json!(["packages/mcp/mcp-account/src/locales.ts","text", normalized,*trace.borrow()]));
}
{
let realm=Modules::default();
let owner=realm.port_locales_27eb2230124d();
let trace=Rc::new(RefCell::new(Vec::<serde_json::Value>::new()));
let result=owner.f_text(ported_runtime::native_text_tables::port_locales_27eb2230124d::T_McpAccountKey::ALL.iter().copied().find(|v|v.as_str()=="badge.connecting").expect("declared key"));
let normalized=match result {
Ok(ported_runtime::public_types::port_types_7f323fe93dec::T_LocalizedText::V1(v))=>{let d=v.dictionary();let entries=d.keys().into_iter().map(|key|match d.get_own(&key.0){MaybeMissing::Present(v)=>json!([key.0,v.0]),_=>panic!("missing computed key")}).collect::<Vec<_>>();json!(entries)},
Ok(_)=>panic!("unexpected value kind"),
Err(Error::NotCallable(message))=>json!(["TypeError",message.0]),Err(Error::OutsideTextDomain)=>panic!("unexpected domain"),Err(Error::Thrown(e))=>json!(e.cause().downcast_ref::<&str>().expect("getter exception")),};
out.push(json!(["packages/mcp/mcp-account/src/locales.ts","text", normalized,*trace.borrow()]));
}
{
let realm=Modules::default();
let owner=realm.port_locales_05573c86fc16();
let trace=Rc::new(RefCell::new(Vec::<serde_json::Value>::new()));
let result=owner.f_escalationDisplayReason(&[97,0,55296,55357,56832,57343],&[97,0,55296,55357,56832,57343,35,49]);
let normalized=match result {
Ok(table)=>{let entries=table.own_keys().into_iter().map(|key|match table.get(&key.0) {Ok(Value::Text(v))=>json!([key.0,v.0]),Ok(Value::Other(ported_runtime::public_types::Unknown::Undefined))=>json!([key.0,"undefined"]),_=>panic!("unexpected result")}).collect::<Vec<_>>();json!(entries)},
Err(Error::NotCallable(message))=>json!(["TypeError",message.0]),Err(Error::OutsideTextDomain)=>panic!("unexpected domain"),Err(Error::Thrown(e))=>json!(e.cause().downcast_ref::<&str>().expect("getter exception")),};
out.push(json!(["packages/sandbox/sandbox/src/locales.ts","escalationDisplayReason", normalized,*trace.borrow()]));
}
{
let realm=Modules::default();
let owner=realm.port_locales_05573c86fc16();
let trace=Rc::new(RefCell::new(Vec::<serde_json::Value>::new()));
let result=owner.f_escalationDisplayReason(&[],&[97,0,55296,55357,56832,57343,35,49]);
let normalized=match result {
Ok(table)=>{let entries=table.own_keys().into_iter().map(|key|match table.get(&key.0) {Ok(Value::Text(v))=>json!([key.0,v.0]),Ok(Value::Other(ported_runtime::public_types::Unknown::Undefined))=>json!([key.0,"undefined"]),_=>panic!("unexpected result")}).collect::<Vec<_>>();json!(entries)},
Err(Error::NotCallable(message))=>json!(["TypeError",message.0]),Err(Error::OutsideTextDomain)=>panic!("unexpected domain"),Err(Error::Thrown(e))=>json!(e.cause().downcast_ref::<&str>().expect("getter exception")),};
out.push(json!(["packages/sandbox/sandbox/src/locales.ts","escalationDisplayReason", normalized,*trace.borrow()]));
}
{
let realm=Modules::default();
let owner=realm.port_locales_05573c86fc16();
let trace=Rc::new(RefCell::new(Vec::<serde_json::Value>::new()));
let result=owner.f_escalationDisplayReason(&[97,0,55296,55357,56832,57343],&[]);
let normalized=match result {
Ok(table)=>{let entries=table.own_keys().into_iter().map(|key|match table.get(&key.0) {Ok(Value::Text(v))=>json!([key.0,v.0]),Ok(Value::Other(ported_runtime::public_types::Unknown::Undefined))=>json!([key.0,"undefined"]),_=>panic!("unexpected result")}).collect::<Vec<_>>();json!(entries)},
Err(Error::NotCallable(message))=>json!(["TypeError",message.0]),Err(Error::OutsideTextDomain)=>panic!("unexpected domain"),Err(Error::Thrown(e))=>json!(e.cause().downcast_ref::<&str>().expect("getter exception")),};
out.push(json!(["packages/sandbox/sandbox/src/locales.ts","escalationDisplayReason", normalized,*trace.borrow()]));
}
{
let realm=Modules::default();
let owner=realm.port_locales_05573c86fc16();
let trace=Rc::new(RefCell::new(Vec::<serde_json::Value>::new()));
let table = owner.C_en();
let seen=trace.clone();
let original=table.clone();
let callback=Formatter::new(move |receiver,args| {seen.borrow_mut().push(json!([receiver.same_object(&original),args]));Ok(text("changed"))});
let seen=trace.clone();
let original=table.clone();
table.define_getter(&[101,115,99,97,108,97,116,105,111,110], move |receiver| {seen.borrow_mut().push(json!(receiver.same_object(&original)));Ok(Value::Formatter(callback.clone()))});
let result=owner.f_escalationDisplayReason(&[97,0,55296,55357,56832,57343],&[97,0,55296,55357,56832,57343,35,49]);
let normalized=match result {
Ok(table)=>{let entries=table.own_keys().into_iter().map(|key|match table.get(&key.0) {Ok(Value::Text(v))=>json!([key.0,v.0]),Ok(Value::Other(ported_runtime::public_types::Unknown::Undefined))=>json!([key.0,"undefined"]),_=>panic!("unexpected result")}).collect::<Vec<_>>();json!(entries)},
Err(Error::NotCallable(message))=>json!(["TypeError",message.0]),Err(Error::OutsideTextDomain)=>panic!("unexpected domain"),Err(Error::Thrown(e))=>json!(e.cause().downcast_ref::<&str>().expect("getter exception")),};
out.push(json!(["packages/sandbox/sandbox/src/locales.ts","escalationDisplayReason", normalized,*trace.borrow()]));
}
{
let realm=Modules::default();
let owner=realm.port_locales_05573c86fc16();
let trace=Rc::new(RefCell::new(Vec::<serde_json::Value>::new()));
let table = owner.C_en();
let seen=trace.clone();
let original=table.clone();
let callback=Formatter::new(move |receiver,args| {seen.borrow_mut().push(json!([receiver.same_object(&original),args]));Ok(text("changed"))});
table.delete(&[101,115,99,97,108,97,116,105,111,110]);
table.set_inherited_reader(move |_,_| Ok(Value::Formatter(callback.clone())));
let result=owner.f_escalationDisplayReason(&[97,0,55296,55357,56832,57343],&[97,0,55296,55357,56832,57343,35,49]);
let normalized=match result {
Ok(table)=>{let entries=table.own_keys().into_iter().map(|key|match table.get(&key.0) {Ok(Value::Text(v))=>json!([key.0,v.0]),Ok(Value::Other(ported_runtime::public_types::Unknown::Undefined))=>json!([key.0,"undefined"]),_=>panic!("unexpected result")}).collect::<Vec<_>>();json!(entries)},
Err(Error::NotCallable(message))=>json!(["TypeError",message.0]),Err(Error::OutsideTextDomain)=>panic!("unexpected domain"),Err(Error::Thrown(e))=>json!(e.cause().downcast_ref::<&str>().expect("getter exception")),};
out.push(json!(["packages/sandbox/sandbox/src/locales.ts","escalationDisplayReason", normalized,*trace.borrow()]));
}
{
let realm=Modules::default();
let owner=realm.port_locales_05573c86fc16();
let trace=Rc::new(RefCell::new(Vec::<serde_json::Value>::new()));
let table = owner.C_en();
table.set(&[101,115,99,97,108,97,116,105,111,110], text("invalid"));
let result=owner.f_escalationDisplayReason(&[97,0,55296,55357,56832,57343],&[97,0,55296,55357,56832,57343,35,49]);
let normalized=match result {
Ok(table)=>{let entries=table.own_keys().into_iter().map(|key|match table.get(&key.0) {Ok(Value::Text(v))=>json!([key.0,v.0]),Ok(Value::Other(ported_runtime::public_types::Unknown::Undefined))=>json!([key.0,"undefined"]),_=>panic!("unexpected result")}).collect::<Vec<_>>();json!(entries)},
Err(Error::NotCallable(message))=>json!(["TypeError",message.0]),Err(Error::OutsideTextDomain)=>panic!("unexpected domain"),Err(Error::Thrown(e))=>json!(e.cause().downcast_ref::<&str>().expect("getter exception")),};
out.push(json!(["packages/sandbox/sandbox/src/locales.ts","escalationDisplayReason", normalized,*trace.borrow()]));
}
{
let realm=Modules::default();
let owner=realm.port_locales_05573c86fc16();
let trace=Rc::new(RefCell::new(Vec::<serde_json::Value>::new()));
let table = owner.C_en();
let seen=trace.clone();
let original=table.clone();
table.define_getter(&[101,115,99,97,108,97,116,105,111,110], move |receiver| {seen.borrow_mut().push(json!(original.same_object(receiver)));Err(Error::Thrown(ported_runtime::native_callback_exception::CallbackException::new(ported_runtime::error_classes::NativeCause::new("getter"), |_|Ok(WireText(vec![]))))) });
let result=owner.f_escalationDisplayReason(&[97,0,55296,55357,56832,57343],&[97,0,55296,55357,56832,57343,35,49]);
let normalized=match result {
Ok(table)=>{let entries=table.own_keys().into_iter().map(|key|match table.get(&key.0) {Ok(Value::Text(v))=>json!([key.0,v.0]),Ok(Value::Other(ported_runtime::public_types::Unknown::Undefined))=>json!([key.0,"undefined"]),_=>panic!("unexpected result")}).collect::<Vec<_>>();json!(entries)},
Err(Error::NotCallable(message))=>json!(["TypeError",message.0]),Err(Error::OutsideTextDomain)=>panic!("unexpected domain"),Err(Error::Thrown(e))=>json!(e.cause().downcast_ref::<&str>().expect("getter exception")),};
out.push(json!(["packages/sandbox/sandbox/src/locales.ts","escalationDisplayReason", normalized,*trace.borrow()]));
}
{
let realm=Modules::default();
let owner=realm.port_locales_05573c86fc16();
let trace=Rc::new(RefCell::new(Vec::<serde_json::Value>::new()));
let table = owner.C_zh();
let seen=trace.clone();
let original=table.clone();
let callback=Formatter::new(move |receiver,args| {seen.borrow_mut().push(json!([receiver.same_object(&original),args]));Ok(text("changed"))});
let seen=trace.clone();
let original=table.clone();
table.define_getter(&[101,115,99,97,108,97,116,105,111,110], move |receiver| {seen.borrow_mut().push(json!(receiver.same_object(&original)));Ok(Value::Formatter(callback.clone()))});
let result=owner.f_escalationDisplayReason(&[97,0,55296,55357,56832,57343],&[97,0,55296,55357,56832,57343,35,49]);
let normalized=match result {
Ok(table)=>{let entries=table.own_keys().into_iter().map(|key|match table.get(&key.0) {Ok(Value::Text(v))=>json!([key.0,v.0]),Ok(Value::Other(ported_runtime::public_types::Unknown::Undefined))=>json!([key.0,"undefined"]),_=>panic!("unexpected result")}).collect::<Vec<_>>();json!(entries)},
Err(Error::NotCallable(message))=>json!(["TypeError",message.0]),Err(Error::OutsideTextDomain)=>panic!("unexpected domain"),Err(Error::Thrown(e))=>json!(e.cause().downcast_ref::<&str>().expect("getter exception")),};
out.push(json!(["packages/sandbox/sandbox/src/locales.ts","escalationDisplayReason", normalized,*trace.borrow()]));
}
{
let realm=Modules::default();
let owner=realm.port_locales_05573c86fc16();
let trace=Rc::new(RefCell::new(Vec::<serde_json::Value>::new()));
let table = owner.C_zh();
let seen=trace.clone();
let original=table.clone();
let callback=Formatter::new(move |receiver,args| {seen.borrow_mut().push(json!([receiver.same_object(&original),args]));Ok(text("changed"))});
table.delete(&[101,115,99,97,108,97,116,105,111,110]);
table.set_inherited_reader(move |_,_| Ok(Value::Formatter(callback.clone())));
let result=owner.f_escalationDisplayReason(&[97,0,55296,55357,56832,57343],&[97,0,55296,55357,56832,57343,35,49]);
let normalized=match result {
Ok(table)=>{let entries=table.own_keys().into_iter().map(|key|match table.get(&key.0) {Ok(Value::Text(v))=>json!([key.0,v.0]),Ok(Value::Other(ported_runtime::public_types::Unknown::Undefined))=>json!([key.0,"undefined"]),_=>panic!("unexpected result")}).collect::<Vec<_>>();json!(entries)},
Err(Error::NotCallable(message))=>json!(["TypeError",message.0]),Err(Error::OutsideTextDomain)=>panic!("unexpected domain"),Err(Error::Thrown(e))=>json!(e.cause().downcast_ref::<&str>().expect("getter exception")),};
out.push(json!(["packages/sandbox/sandbox/src/locales.ts","escalationDisplayReason", normalized,*trace.borrow()]));
}
{
let realm=Modules::default();
let owner=realm.port_locales_05573c86fc16();
let trace=Rc::new(RefCell::new(Vec::<serde_json::Value>::new()));
let table = owner.C_zh();
table.set(&[101,115,99,97,108,97,116,105,111,110], text("invalid"));
let result=owner.f_escalationDisplayReason(&[97,0,55296,55357,56832,57343],&[97,0,55296,55357,56832,57343,35,49]);
let normalized=match result {
Ok(table)=>{let entries=table.own_keys().into_iter().map(|key|match table.get(&key.0) {Ok(Value::Text(v))=>json!([key.0,v.0]),Ok(Value::Other(ported_runtime::public_types::Unknown::Undefined))=>json!([key.0,"undefined"]),_=>panic!("unexpected result")}).collect::<Vec<_>>();json!(entries)},
Err(Error::NotCallable(message))=>json!(["TypeError",message.0]),Err(Error::OutsideTextDomain)=>panic!("unexpected domain"),Err(Error::Thrown(e))=>json!(e.cause().downcast_ref::<&str>().expect("getter exception")),};
out.push(json!(["packages/sandbox/sandbox/src/locales.ts","escalationDisplayReason", normalized,*trace.borrow()]));
}
{
let realm=Modules::default();
let owner=realm.port_locales_05573c86fc16();
let trace=Rc::new(RefCell::new(Vec::<serde_json::Value>::new()));
let table = owner.C_zh();
let seen=trace.clone();
let original=table.clone();
table.define_getter(&[101,115,99,97,108,97,116,105,111,110], move |receiver| {seen.borrow_mut().push(json!(original.same_object(receiver)));Err(Error::Thrown(ported_runtime::native_callback_exception::CallbackException::new(ported_runtime::error_classes::NativeCause::new("getter"), |_|Ok(WireText(vec![]))))) });
let result=owner.f_escalationDisplayReason(&[97,0,55296,55357,56832,57343],&[97,0,55296,55357,56832,57343,35,49]);
let normalized=match result {
Ok(table)=>{let entries=table.own_keys().into_iter().map(|key|match table.get(&key.0) {Ok(Value::Text(v))=>json!([key.0,v.0]),Ok(Value::Other(ported_runtime::public_types::Unknown::Undefined))=>json!([key.0,"undefined"]),_=>panic!("unexpected result")}).collect::<Vec<_>>();json!(entries)},
Err(Error::NotCallable(message))=>json!(["TypeError",message.0]),Err(Error::OutsideTextDomain)=>panic!("unexpected domain"),Err(Error::Thrown(e))=>json!(e.cause().downcast_ref::<&str>().expect("getter exception")),};
out.push(json!(["packages/sandbox/sandbox/src/locales.ts","escalationDisplayReason", normalized,*trace.borrow()]));
}
{
let realm=Modules::default();
let owner=realm.port_locales_05573c86fc16();
let trace=Rc::new(RefCell::new(Vec::<serde_json::Value>::new()));
let table = owner.C_ja();
let seen=trace.clone();
let original=table.clone();
let callback=Formatter::new(move |receiver,args| {seen.borrow_mut().push(json!([receiver.same_object(&original),args]));Ok(text("changed"))});
let seen=trace.clone();
let original=table.clone();
table.define_getter(&[101,115,99,97,108,97,116,105,111,110], move |receiver| {seen.borrow_mut().push(json!(receiver.same_object(&original)));Ok(Value::Formatter(callback.clone()))});
let result=owner.f_escalationDisplayReason(&[97,0,55296,55357,56832,57343],&[97,0,55296,55357,56832,57343,35,49]);
let normalized=match result {
Ok(table)=>{let entries=table.own_keys().into_iter().map(|key|match table.get(&key.0) {Ok(Value::Text(v))=>json!([key.0,v.0]),Ok(Value::Other(ported_runtime::public_types::Unknown::Undefined))=>json!([key.0,"undefined"]),_=>panic!("unexpected result")}).collect::<Vec<_>>();json!(entries)},
Err(Error::NotCallable(message))=>json!(["TypeError",message.0]),Err(Error::OutsideTextDomain)=>panic!("unexpected domain"),Err(Error::Thrown(e))=>json!(e.cause().downcast_ref::<&str>().expect("getter exception")),};
out.push(json!(["packages/sandbox/sandbox/src/locales.ts","escalationDisplayReason", normalized,*trace.borrow()]));
}
{
let realm=Modules::default();
let owner=realm.port_locales_05573c86fc16();
let trace=Rc::new(RefCell::new(Vec::<serde_json::Value>::new()));
let table = owner.C_ja();
let seen=trace.clone();
let original=table.clone();
let callback=Formatter::new(move |receiver,args| {seen.borrow_mut().push(json!([receiver.same_object(&original),args]));Ok(text("changed"))});
table.delete(&[101,115,99,97,108,97,116,105,111,110]);
table.set_inherited_reader(move |_,_| Ok(Value::Formatter(callback.clone())));
let result=owner.f_escalationDisplayReason(&[97,0,55296,55357,56832,57343],&[97,0,55296,55357,56832,57343,35,49]);
let normalized=match result {
Ok(table)=>{let entries=table.own_keys().into_iter().map(|key|match table.get(&key.0) {Ok(Value::Text(v))=>json!([key.0,v.0]),Ok(Value::Other(ported_runtime::public_types::Unknown::Undefined))=>json!([key.0,"undefined"]),_=>panic!("unexpected result")}).collect::<Vec<_>>();json!(entries)},
Err(Error::NotCallable(message))=>json!(["TypeError",message.0]),Err(Error::OutsideTextDomain)=>panic!("unexpected domain"),Err(Error::Thrown(e))=>json!(e.cause().downcast_ref::<&str>().expect("getter exception")),};
out.push(json!(["packages/sandbox/sandbox/src/locales.ts","escalationDisplayReason", normalized,*trace.borrow()]));
}
{
let realm=Modules::default();
let owner=realm.port_locales_05573c86fc16();
let trace=Rc::new(RefCell::new(Vec::<serde_json::Value>::new()));
let table = owner.C_ja();
table.set(&[101,115,99,97,108,97,116,105,111,110], text("invalid"));
let result=owner.f_escalationDisplayReason(&[97,0,55296,55357,56832,57343],&[97,0,55296,55357,56832,57343,35,49]);
let normalized=match result {
Ok(table)=>{let entries=table.own_keys().into_iter().map(|key|match table.get(&key.0) {Ok(Value::Text(v))=>json!([key.0,v.0]),Ok(Value::Other(ported_runtime::public_types::Unknown::Undefined))=>json!([key.0,"undefined"]),_=>panic!("unexpected result")}).collect::<Vec<_>>();json!(entries)},
Err(Error::NotCallable(message))=>json!(["TypeError",message.0]),Err(Error::OutsideTextDomain)=>panic!("unexpected domain"),Err(Error::Thrown(e))=>json!(e.cause().downcast_ref::<&str>().expect("getter exception")),};
out.push(json!(["packages/sandbox/sandbox/src/locales.ts","escalationDisplayReason", normalized,*trace.borrow()]));
}
{
let realm=Modules::default();
let owner=realm.port_locales_05573c86fc16();
let trace=Rc::new(RefCell::new(Vec::<serde_json::Value>::new()));
let table = owner.C_ja();
let seen=trace.clone();
let original=table.clone();
table.define_getter(&[101,115,99,97,108,97,116,105,111,110], move |receiver| {seen.borrow_mut().push(json!(original.same_object(receiver)));Err(Error::Thrown(ported_runtime::native_callback_exception::CallbackException::new(ported_runtime::error_classes::NativeCause::new("getter"), |_|Ok(WireText(vec![]))))) });
let result=owner.f_escalationDisplayReason(&[97,0,55296,55357,56832,57343],&[97,0,55296,55357,56832,57343,35,49]);
let normalized=match result {
Ok(table)=>{let entries=table.own_keys().into_iter().map(|key|match table.get(&key.0) {Ok(Value::Text(v))=>json!([key.0,v.0]),Ok(Value::Other(ported_runtime::public_types::Unknown::Undefined))=>json!([key.0,"undefined"]),_=>panic!("unexpected result")}).collect::<Vec<_>>();json!(entries)},
Err(Error::NotCallable(message))=>json!(["TypeError",message.0]),Err(Error::OutsideTextDomain)=>panic!("unexpected domain"),Err(Error::Thrown(e))=>json!(e.cause().downcast_ref::<&str>().expect("getter exception")),};
out.push(json!(["packages/sandbox/sandbox/src/locales.ts","escalationDisplayReason", normalized,*trace.borrow()]));
}
{
let realm=Modules::default();
let owner=realm.port_locales_05573c86fc16();
let trace=Rc::new(RefCell::new(Vec::<serde_json::Value>::new()));
let table = owner.C_es();
let seen=trace.clone();
let original=table.clone();
let callback=Formatter::new(move |receiver,args| {seen.borrow_mut().push(json!([receiver.same_object(&original),args]));Ok(text("changed"))});
let seen=trace.clone();
let original=table.clone();
table.define_getter(&[101,115,99,97,108,97,116,105,111,110], move |receiver| {seen.borrow_mut().push(json!(receiver.same_object(&original)));Ok(Value::Formatter(callback.clone()))});
let result=owner.f_escalationDisplayReason(&[97,0,55296,55357,56832,57343],&[97,0,55296,55357,56832,57343,35,49]);
let normalized=match result {
Ok(table)=>{let entries=table.own_keys().into_iter().map(|key|match table.get(&key.0) {Ok(Value::Text(v))=>json!([key.0,v.0]),Ok(Value::Other(ported_runtime::public_types::Unknown::Undefined))=>json!([key.0,"undefined"]),_=>panic!("unexpected result")}).collect::<Vec<_>>();json!(entries)},
Err(Error::NotCallable(message))=>json!(["TypeError",message.0]),Err(Error::OutsideTextDomain)=>panic!("unexpected domain"),Err(Error::Thrown(e))=>json!(e.cause().downcast_ref::<&str>().expect("getter exception")),};
out.push(json!(["packages/sandbox/sandbox/src/locales.ts","escalationDisplayReason", normalized,*trace.borrow()]));
}
{
let realm=Modules::default();
let owner=realm.port_locales_05573c86fc16();
let trace=Rc::new(RefCell::new(Vec::<serde_json::Value>::new()));
let table = owner.C_es();
let seen=trace.clone();
let original=table.clone();
let callback=Formatter::new(move |receiver,args| {seen.borrow_mut().push(json!([receiver.same_object(&original),args]));Ok(text("changed"))});
table.delete(&[101,115,99,97,108,97,116,105,111,110]);
table.set_inherited_reader(move |_,_| Ok(Value::Formatter(callback.clone())));
let result=owner.f_escalationDisplayReason(&[97,0,55296,55357,56832,57343],&[97,0,55296,55357,56832,57343,35,49]);
let normalized=match result {
Ok(table)=>{let entries=table.own_keys().into_iter().map(|key|match table.get(&key.0) {Ok(Value::Text(v))=>json!([key.0,v.0]),Ok(Value::Other(ported_runtime::public_types::Unknown::Undefined))=>json!([key.0,"undefined"]),_=>panic!("unexpected result")}).collect::<Vec<_>>();json!(entries)},
Err(Error::NotCallable(message))=>json!(["TypeError",message.0]),Err(Error::OutsideTextDomain)=>panic!("unexpected domain"),Err(Error::Thrown(e))=>json!(e.cause().downcast_ref::<&str>().expect("getter exception")),};
out.push(json!(["packages/sandbox/sandbox/src/locales.ts","escalationDisplayReason", normalized,*trace.borrow()]));
}
{
let realm=Modules::default();
let owner=realm.port_locales_05573c86fc16();
let trace=Rc::new(RefCell::new(Vec::<serde_json::Value>::new()));
let table = owner.C_es();
table.set(&[101,115,99,97,108,97,116,105,111,110], text("invalid"));
let result=owner.f_escalationDisplayReason(&[97,0,55296,55357,56832,57343],&[97,0,55296,55357,56832,57343,35,49]);
let normalized=match result {
Ok(table)=>{let entries=table.own_keys().into_iter().map(|key|match table.get(&key.0) {Ok(Value::Text(v))=>json!([key.0,v.0]),Ok(Value::Other(ported_runtime::public_types::Unknown::Undefined))=>json!([key.0,"undefined"]),_=>panic!("unexpected result")}).collect::<Vec<_>>();json!(entries)},
Err(Error::NotCallable(message))=>json!(["TypeError",message.0]),Err(Error::OutsideTextDomain)=>panic!("unexpected domain"),Err(Error::Thrown(e))=>json!(e.cause().downcast_ref::<&str>().expect("getter exception")),};
out.push(json!(["packages/sandbox/sandbox/src/locales.ts","escalationDisplayReason", normalized,*trace.borrow()]));
}
{
let realm=Modules::default();
let owner=realm.port_locales_05573c86fc16();
let trace=Rc::new(RefCell::new(Vec::<serde_json::Value>::new()));
let table = owner.C_es();
let seen=trace.clone();
let original=table.clone();
table.define_getter(&[101,115,99,97,108,97,116,105,111,110], move |receiver| {seen.borrow_mut().push(json!(original.same_object(receiver)));Err(Error::Thrown(ported_runtime::native_callback_exception::CallbackException::new(ported_runtime::error_classes::NativeCause::new("getter"), |_|Ok(WireText(vec![]))))) });
let result=owner.f_escalationDisplayReason(&[97,0,55296,55357,56832,57343],&[97,0,55296,55357,56832,57343,35,49]);
let normalized=match result {
Ok(table)=>{let entries=table.own_keys().into_iter().map(|key|match table.get(&key.0) {Ok(Value::Text(v))=>json!([key.0,v.0]),Ok(Value::Other(ported_runtime::public_types::Unknown::Undefined))=>json!([key.0,"undefined"]),_=>panic!("unexpected result")}).collect::<Vec<_>>();json!(entries)},
Err(Error::NotCallable(message))=>json!(["TypeError",message.0]),Err(Error::OutsideTextDomain)=>panic!("unexpected domain"),Err(Error::Thrown(e))=>json!(e.cause().downcast_ref::<&str>().expect("getter exception")),};
out.push(json!(["packages/sandbox/sandbox/src/locales.ts","escalationDisplayReason", normalized,*trace.borrow()]));
}
{
let realm=Modules::default();
let owner=realm.port_locales_05573c86fc16();
let trace=Rc::new(RefCell::new(Vec::<serde_json::Value>::new()));
let table = owner.C_fr();
let seen=trace.clone();
let original=table.clone();
let callback=Formatter::new(move |receiver,args| {seen.borrow_mut().push(json!([receiver.same_object(&original),args]));Ok(text("changed"))});
let seen=trace.clone();
let original=table.clone();
table.define_getter(&[101,115,99,97,108,97,116,105,111,110], move |receiver| {seen.borrow_mut().push(json!(receiver.same_object(&original)));Ok(Value::Formatter(callback.clone()))});
let result=owner.f_escalationDisplayReason(&[97,0,55296,55357,56832,57343],&[97,0,55296,55357,56832,57343,35,49]);
let normalized=match result {
Ok(table)=>{let entries=table.own_keys().into_iter().map(|key|match table.get(&key.0) {Ok(Value::Text(v))=>json!([key.0,v.0]),Ok(Value::Other(ported_runtime::public_types::Unknown::Undefined))=>json!([key.0,"undefined"]),_=>panic!("unexpected result")}).collect::<Vec<_>>();json!(entries)},
Err(Error::NotCallable(message))=>json!(["TypeError",message.0]),Err(Error::OutsideTextDomain)=>panic!("unexpected domain"),Err(Error::Thrown(e))=>json!(e.cause().downcast_ref::<&str>().expect("getter exception")),};
out.push(json!(["packages/sandbox/sandbox/src/locales.ts","escalationDisplayReason", normalized,*trace.borrow()]));
}
{
let realm=Modules::default();
let owner=realm.port_locales_05573c86fc16();
let trace=Rc::new(RefCell::new(Vec::<serde_json::Value>::new()));
let table = owner.C_fr();
let seen=trace.clone();
let original=table.clone();
let callback=Formatter::new(move |receiver,args| {seen.borrow_mut().push(json!([receiver.same_object(&original),args]));Ok(text("changed"))});
table.delete(&[101,115,99,97,108,97,116,105,111,110]);
table.set_inherited_reader(move |_,_| Ok(Value::Formatter(callback.clone())));
let result=owner.f_escalationDisplayReason(&[97,0,55296,55357,56832,57343],&[97,0,55296,55357,56832,57343,35,49]);
let normalized=match result {
Ok(table)=>{let entries=table.own_keys().into_iter().map(|key|match table.get(&key.0) {Ok(Value::Text(v))=>json!([key.0,v.0]),Ok(Value::Other(ported_runtime::public_types::Unknown::Undefined))=>json!([key.0,"undefined"]),_=>panic!("unexpected result")}).collect::<Vec<_>>();json!(entries)},
Err(Error::NotCallable(message))=>json!(["TypeError",message.0]),Err(Error::OutsideTextDomain)=>panic!("unexpected domain"),Err(Error::Thrown(e))=>json!(e.cause().downcast_ref::<&str>().expect("getter exception")),};
out.push(json!(["packages/sandbox/sandbox/src/locales.ts","escalationDisplayReason", normalized,*trace.borrow()]));
}
{
let realm=Modules::default();
let owner=realm.port_locales_05573c86fc16();
let trace=Rc::new(RefCell::new(Vec::<serde_json::Value>::new()));
let table = owner.C_fr();
table.set(&[101,115,99,97,108,97,116,105,111,110], text("invalid"));
let result=owner.f_escalationDisplayReason(&[97,0,55296,55357,56832,57343],&[97,0,55296,55357,56832,57343,35,49]);
let normalized=match result {
Ok(table)=>{let entries=table.own_keys().into_iter().map(|key|match table.get(&key.0) {Ok(Value::Text(v))=>json!([key.0,v.0]),Ok(Value::Other(ported_runtime::public_types::Unknown::Undefined))=>json!([key.0,"undefined"]),_=>panic!("unexpected result")}).collect::<Vec<_>>();json!(entries)},
Err(Error::NotCallable(message))=>json!(["TypeError",message.0]),Err(Error::OutsideTextDomain)=>panic!("unexpected domain"),Err(Error::Thrown(e))=>json!(e.cause().downcast_ref::<&str>().expect("getter exception")),};
out.push(json!(["packages/sandbox/sandbox/src/locales.ts","escalationDisplayReason", normalized,*trace.borrow()]));
}
{
let realm=Modules::default();
let owner=realm.port_locales_05573c86fc16();
let trace=Rc::new(RefCell::new(Vec::<serde_json::Value>::new()));
let table = owner.C_fr();
let seen=trace.clone();
let original=table.clone();
table.define_getter(&[101,115,99,97,108,97,116,105,111,110], move |receiver| {seen.borrow_mut().push(json!(original.same_object(receiver)));Err(Error::Thrown(ported_runtime::native_callback_exception::CallbackException::new(ported_runtime::error_classes::NativeCause::new("getter"), |_|Ok(WireText(vec![]))))) });
let result=owner.f_escalationDisplayReason(&[97,0,55296,55357,56832,57343],&[97,0,55296,55357,56832,57343,35,49]);
let normalized=match result {
Ok(table)=>{let entries=table.own_keys().into_iter().map(|key|match table.get(&key.0) {Ok(Value::Text(v))=>json!([key.0,v.0]),Ok(Value::Other(ported_runtime::public_types::Unknown::Undefined))=>json!([key.0,"undefined"]),_=>panic!("unexpected result")}).collect::<Vec<_>>();json!(entries)},
Err(Error::NotCallable(message))=>json!(["TypeError",message.0]),Err(Error::OutsideTextDomain)=>panic!("unexpected domain"),Err(Error::Thrown(e))=>json!(e.cause().downcast_ref::<&str>().expect("getter exception")),};
out.push(json!(["packages/sandbox/sandbox/src/locales.ts","escalationDisplayReason", normalized,*trace.borrow()]));
}
{
let realm=Modules::default();
let owner=realm.port_locales_05573c86fc16();
let trace=Rc::new(RefCell::new(Vec::<serde_json::Value>::new()));
let table = owner.C_de();
let seen=trace.clone();
let original=table.clone();
let callback=Formatter::new(move |receiver,args| {seen.borrow_mut().push(json!([receiver.same_object(&original),args]));Ok(text("changed"))});
let seen=trace.clone();
let original=table.clone();
table.define_getter(&[101,115,99,97,108,97,116,105,111,110], move |receiver| {seen.borrow_mut().push(json!(receiver.same_object(&original)));Ok(Value::Formatter(callback.clone()))});
let result=owner.f_escalationDisplayReason(&[97,0,55296,55357,56832,57343],&[97,0,55296,55357,56832,57343,35,49]);
let normalized=match result {
Ok(table)=>{let entries=table.own_keys().into_iter().map(|key|match table.get(&key.0) {Ok(Value::Text(v))=>json!([key.0,v.0]),Ok(Value::Other(ported_runtime::public_types::Unknown::Undefined))=>json!([key.0,"undefined"]),_=>panic!("unexpected result")}).collect::<Vec<_>>();json!(entries)},
Err(Error::NotCallable(message))=>json!(["TypeError",message.0]),Err(Error::OutsideTextDomain)=>panic!("unexpected domain"),Err(Error::Thrown(e))=>json!(e.cause().downcast_ref::<&str>().expect("getter exception")),};
out.push(json!(["packages/sandbox/sandbox/src/locales.ts","escalationDisplayReason", normalized,*trace.borrow()]));
}
{
let realm=Modules::default();
let owner=realm.port_locales_05573c86fc16();
let trace=Rc::new(RefCell::new(Vec::<serde_json::Value>::new()));
let table = owner.C_de();
let seen=trace.clone();
let original=table.clone();
let callback=Formatter::new(move |receiver,args| {seen.borrow_mut().push(json!([receiver.same_object(&original),args]));Ok(text("changed"))});
table.delete(&[101,115,99,97,108,97,116,105,111,110]);
table.set_inherited_reader(move |_,_| Ok(Value::Formatter(callback.clone())));
let result=owner.f_escalationDisplayReason(&[97,0,55296,55357,56832,57343],&[97,0,55296,55357,56832,57343,35,49]);
let normalized=match result {
Ok(table)=>{let entries=table.own_keys().into_iter().map(|key|match table.get(&key.0) {Ok(Value::Text(v))=>json!([key.0,v.0]),Ok(Value::Other(ported_runtime::public_types::Unknown::Undefined))=>json!([key.0,"undefined"]),_=>panic!("unexpected result")}).collect::<Vec<_>>();json!(entries)},
Err(Error::NotCallable(message))=>json!(["TypeError",message.0]),Err(Error::OutsideTextDomain)=>panic!("unexpected domain"),Err(Error::Thrown(e))=>json!(e.cause().downcast_ref::<&str>().expect("getter exception")),};
out.push(json!(["packages/sandbox/sandbox/src/locales.ts","escalationDisplayReason", normalized,*trace.borrow()]));
}
{
let realm=Modules::default();
let owner=realm.port_locales_05573c86fc16();
let trace=Rc::new(RefCell::new(Vec::<serde_json::Value>::new()));
let table = owner.C_de();
table.set(&[101,115,99,97,108,97,116,105,111,110], text("invalid"));
let result=owner.f_escalationDisplayReason(&[97,0,55296,55357,56832,57343],&[97,0,55296,55357,56832,57343,35,49]);
let normalized=match result {
Ok(table)=>{let entries=table.own_keys().into_iter().map(|key|match table.get(&key.0) {Ok(Value::Text(v))=>json!([key.0,v.0]),Ok(Value::Other(ported_runtime::public_types::Unknown::Undefined))=>json!([key.0,"undefined"]),_=>panic!("unexpected result")}).collect::<Vec<_>>();json!(entries)},
Err(Error::NotCallable(message))=>json!(["TypeError",message.0]),Err(Error::OutsideTextDomain)=>panic!("unexpected domain"),Err(Error::Thrown(e))=>json!(e.cause().downcast_ref::<&str>().expect("getter exception")),};
out.push(json!(["packages/sandbox/sandbox/src/locales.ts","escalationDisplayReason", normalized,*trace.borrow()]));
}
{
let realm=Modules::default();
let owner=realm.port_locales_05573c86fc16();
let trace=Rc::new(RefCell::new(Vec::<serde_json::Value>::new()));
let table = owner.C_de();
let seen=trace.clone();
let original=table.clone();
table.define_getter(&[101,115,99,97,108,97,116,105,111,110], move |receiver| {seen.borrow_mut().push(json!(original.same_object(receiver)));Err(Error::Thrown(ported_runtime::native_callback_exception::CallbackException::new(ported_runtime::error_classes::NativeCause::new("getter"), |_|Ok(WireText(vec![]))))) });
let result=owner.f_escalationDisplayReason(&[97,0,55296,55357,56832,57343],&[97,0,55296,55357,56832,57343,35,49]);
let normalized=match result {
Ok(table)=>{let entries=table.own_keys().into_iter().map(|key|match table.get(&key.0) {Ok(Value::Text(v))=>json!([key.0,v.0]),Ok(Value::Other(ported_runtime::public_types::Unknown::Undefined))=>json!([key.0,"undefined"]),_=>panic!("unexpected result")}).collect::<Vec<_>>();json!(entries)},
Err(Error::NotCallable(message))=>json!(["TypeError",message.0]),Err(Error::OutsideTextDomain)=>panic!("unexpected domain"),Err(Error::Thrown(e))=>json!(e.cause().downcast_ref::<&str>().expect("getter exception")),};
out.push(json!(["packages/sandbox/sandbox/src/locales.ts","escalationDisplayReason", normalized,*trace.borrow()]));
}
{
let realm=Modules::default();
let owner=realm.port_locales_05573c86fc16();
let trace=Rc::new(RefCell::new(Vec::<serde_json::Value>::new()));
let table = owner.C_ru();
let seen=trace.clone();
let original=table.clone();
let callback=Formatter::new(move |receiver,args| {seen.borrow_mut().push(json!([receiver.same_object(&original),args]));Ok(text("changed"))});
let seen=trace.clone();
let original=table.clone();
table.define_getter(&[101,115,99,97,108,97,116,105,111,110], move |receiver| {seen.borrow_mut().push(json!(receiver.same_object(&original)));Ok(Value::Formatter(callback.clone()))});
let result=owner.f_escalationDisplayReason(&[97,0,55296,55357,56832,57343],&[97,0,55296,55357,56832,57343,35,49]);
let normalized=match result {
Ok(table)=>{let entries=table.own_keys().into_iter().map(|key|match table.get(&key.0) {Ok(Value::Text(v))=>json!([key.0,v.0]),Ok(Value::Other(ported_runtime::public_types::Unknown::Undefined))=>json!([key.0,"undefined"]),_=>panic!("unexpected result")}).collect::<Vec<_>>();json!(entries)},
Err(Error::NotCallable(message))=>json!(["TypeError",message.0]),Err(Error::OutsideTextDomain)=>panic!("unexpected domain"),Err(Error::Thrown(e))=>json!(e.cause().downcast_ref::<&str>().expect("getter exception")),};
out.push(json!(["packages/sandbox/sandbox/src/locales.ts","escalationDisplayReason", normalized,*trace.borrow()]));
}
{
let realm=Modules::default();
let owner=realm.port_locales_05573c86fc16();
let trace=Rc::new(RefCell::new(Vec::<serde_json::Value>::new()));
let table = owner.C_ru();
let seen=trace.clone();
let original=table.clone();
let callback=Formatter::new(move |receiver,args| {seen.borrow_mut().push(json!([receiver.same_object(&original),args]));Ok(text("changed"))});
table.delete(&[101,115,99,97,108,97,116,105,111,110]);
table.set_inherited_reader(move |_,_| Ok(Value::Formatter(callback.clone())));
let result=owner.f_escalationDisplayReason(&[97,0,55296,55357,56832,57343],&[97,0,55296,55357,56832,57343,35,49]);
let normalized=match result {
Ok(table)=>{let entries=table.own_keys().into_iter().map(|key|match table.get(&key.0) {Ok(Value::Text(v))=>json!([key.0,v.0]),Ok(Value::Other(ported_runtime::public_types::Unknown::Undefined))=>json!([key.0,"undefined"]),_=>panic!("unexpected result")}).collect::<Vec<_>>();json!(entries)},
Err(Error::NotCallable(message))=>json!(["TypeError",message.0]),Err(Error::OutsideTextDomain)=>panic!("unexpected domain"),Err(Error::Thrown(e))=>json!(e.cause().downcast_ref::<&str>().expect("getter exception")),};
out.push(json!(["packages/sandbox/sandbox/src/locales.ts","escalationDisplayReason", normalized,*trace.borrow()]));
}
{
let realm=Modules::default();
let owner=realm.port_locales_05573c86fc16();
let trace=Rc::new(RefCell::new(Vec::<serde_json::Value>::new()));
let table = owner.C_ru();
table.set(&[101,115,99,97,108,97,116,105,111,110], text("invalid"));
let result=owner.f_escalationDisplayReason(&[97,0,55296,55357,56832,57343],&[97,0,55296,55357,56832,57343,35,49]);
let normalized=match result {
Ok(table)=>{let entries=table.own_keys().into_iter().map(|key|match table.get(&key.0) {Ok(Value::Text(v))=>json!([key.0,v.0]),Ok(Value::Other(ported_runtime::public_types::Unknown::Undefined))=>json!([key.0,"undefined"]),_=>panic!("unexpected result")}).collect::<Vec<_>>();json!(entries)},
Err(Error::NotCallable(message))=>json!(["TypeError",message.0]),Err(Error::OutsideTextDomain)=>panic!("unexpected domain"),Err(Error::Thrown(e))=>json!(e.cause().downcast_ref::<&str>().expect("getter exception")),};
out.push(json!(["packages/sandbox/sandbox/src/locales.ts","escalationDisplayReason", normalized,*trace.borrow()]));
}
{
let realm=Modules::default();
let owner=realm.port_locales_05573c86fc16();
let trace=Rc::new(RefCell::new(Vec::<serde_json::Value>::new()));
let table = owner.C_ru();
let seen=trace.clone();
let original=table.clone();
table.define_getter(&[101,115,99,97,108,97,116,105,111,110], move |receiver| {seen.borrow_mut().push(json!(original.same_object(receiver)));Err(Error::Thrown(ported_runtime::native_callback_exception::CallbackException::new(ported_runtime::error_classes::NativeCause::new("getter"), |_|Ok(WireText(vec![]))))) });
let result=owner.f_escalationDisplayReason(&[97,0,55296,55357,56832,57343],&[97,0,55296,55357,56832,57343,35,49]);
let normalized=match result {
Ok(table)=>{let entries=table.own_keys().into_iter().map(|key|match table.get(&key.0) {Ok(Value::Text(v))=>json!([key.0,v.0]),Ok(Value::Other(ported_runtime::public_types::Unknown::Undefined))=>json!([key.0,"undefined"]),_=>panic!("unexpected result")}).collect::<Vec<_>>();json!(entries)},
Err(Error::NotCallable(message))=>json!(["TypeError",message.0]),Err(Error::OutsideTextDomain)=>panic!("unexpected domain"),Err(Error::Thrown(e))=>json!(e.cause().downcast_ref::<&str>().expect("getter exception")),};
out.push(json!(["packages/sandbox/sandbox/src/locales.ts","escalationDisplayReason", normalized,*trace.borrow()]));
}
{
let realm=Modules::default();
let owner=realm.port_locales_05573c86fc16();
let trace=Rc::new(RefCell::new(Vec::<serde_json::Value>::new()));
let table = owner.C_pt();
let seen=trace.clone();
let original=table.clone();
let callback=Formatter::new(move |receiver,args| {seen.borrow_mut().push(json!([receiver.same_object(&original),args]));Ok(text("changed"))});
let seen=trace.clone();
let original=table.clone();
table.define_getter(&[101,115,99,97,108,97,116,105,111,110], move |receiver| {seen.borrow_mut().push(json!(receiver.same_object(&original)));Ok(Value::Formatter(callback.clone()))});
let result=owner.f_escalationDisplayReason(&[97,0,55296,55357,56832,57343],&[97,0,55296,55357,56832,57343,35,49]);
let normalized=match result {
Ok(table)=>{let entries=table.own_keys().into_iter().map(|key|match table.get(&key.0) {Ok(Value::Text(v))=>json!([key.0,v.0]),Ok(Value::Other(ported_runtime::public_types::Unknown::Undefined))=>json!([key.0,"undefined"]),_=>panic!("unexpected result")}).collect::<Vec<_>>();json!(entries)},
Err(Error::NotCallable(message))=>json!(["TypeError",message.0]),Err(Error::OutsideTextDomain)=>panic!("unexpected domain"),Err(Error::Thrown(e))=>json!(e.cause().downcast_ref::<&str>().expect("getter exception")),};
out.push(json!(["packages/sandbox/sandbox/src/locales.ts","escalationDisplayReason", normalized,*trace.borrow()]));
}
{
let realm=Modules::default();
let owner=realm.port_locales_05573c86fc16();
let trace=Rc::new(RefCell::new(Vec::<serde_json::Value>::new()));
let table = owner.C_pt();
let seen=trace.clone();
let original=table.clone();
let callback=Formatter::new(move |receiver,args| {seen.borrow_mut().push(json!([receiver.same_object(&original),args]));Ok(text("changed"))});
table.delete(&[101,115,99,97,108,97,116,105,111,110]);
table.set_inherited_reader(move |_,_| Ok(Value::Formatter(callback.clone())));
let result=owner.f_escalationDisplayReason(&[97,0,55296,55357,56832,57343],&[97,0,55296,55357,56832,57343,35,49]);
let normalized=match result {
Ok(table)=>{let entries=table.own_keys().into_iter().map(|key|match table.get(&key.0) {Ok(Value::Text(v))=>json!([key.0,v.0]),Ok(Value::Other(ported_runtime::public_types::Unknown::Undefined))=>json!([key.0,"undefined"]),_=>panic!("unexpected result")}).collect::<Vec<_>>();json!(entries)},
Err(Error::NotCallable(message))=>json!(["TypeError",message.0]),Err(Error::OutsideTextDomain)=>panic!("unexpected domain"),Err(Error::Thrown(e))=>json!(e.cause().downcast_ref::<&str>().expect("getter exception")),};
out.push(json!(["packages/sandbox/sandbox/src/locales.ts","escalationDisplayReason", normalized,*trace.borrow()]));
}
{
let realm=Modules::default();
let owner=realm.port_locales_05573c86fc16();
let trace=Rc::new(RefCell::new(Vec::<serde_json::Value>::new()));
let table = owner.C_pt();
table.set(&[101,115,99,97,108,97,116,105,111,110], text("invalid"));
let result=owner.f_escalationDisplayReason(&[97,0,55296,55357,56832,57343],&[97,0,55296,55357,56832,57343,35,49]);
let normalized=match result {
Ok(table)=>{let entries=table.own_keys().into_iter().map(|key|match table.get(&key.0) {Ok(Value::Text(v))=>json!([key.0,v.0]),Ok(Value::Other(ported_runtime::public_types::Unknown::Undefined))=>json!([key.0,"undefined"]),_=>panic!("unexpected result")}).collect::<Vec<_>>();json!(entries)},
Err(Error::NotCallable(message))=>json!(["TypeError",message.0]),Err(Error::OutsideTextDomain)=>panic!("unexpected domain"),Err(Error::Thrown(e))=>json!(e.cause().downcast_ref::<&str>().expect("getter exception")),};
out.push(json!(["packages/sandbox/sandbox/src/locales.ts","escalationDisplayReason", normalized,*trace.borrow()]));
}
{
let realm=Modules::default();
let owner=realm.port_locales_05573c86fc16();
let trace=Rc::new(RefCell::new(Vec::<serde_json::Value>::new()));
let table = owner.C_pt();
let seen=trace.clone();
let original=table.clone();
table.define_getter(&[101,115,99,97,108,97,116,105,111,110], move |receiver| {seen.borrow_mut().push(json!(original.same_object(receiver)));Err(Error::Thrown(ported_runtime::native_callback_exception::CallbackException::new(ported_runtime::error_classes::NativeCause::new("getter"), |_|Ok(WireText(vec![]))))) });
let result=owner.f_escalationDisplayReason(&[97,0,55296,55357,56832,57343],&[97,0,55296,55357,56832,57343,35,49]);
let normalized=match result {
Ok(table)=>{let entries=table.own_keys().into_iter().map(|key|match table.get(&key.0) {Ok(Value::Text(v))=>json!([key.0,v.0]),Ok(Value::Other(ported_runtime::public_types::Unknown::Undefined))=>json!([key.0,"undefined"]),_=>panic!("unexpected result")}).collect::<Vec<_>>();json!(entries)},
Err(Error::NotCallable(message))=>json!(["TypeError",message.0]),Err(Error::OutsideTextDomain)=>panic!("unexpected domain"),Err(Error::Thrown(e))=>json!(e.cause().downcast_ref::<&str>().expect("getter exception")),};
out.push(json!(["packages/sandbox/sandbox/src/locales.ts","escalationDisplayReason", normalized,*trace.borrow()]));
}
{
let realm=Modules::default();
let owner=realm.port_locales_05573c86fc16();
let trace=Rc::new(RefCell::new(Vec::<serde_json::Value>::new()));
let table = owner.C_en();
let seen=trace.clone();
let original=table.clone();
let callback=Formatter::new(move |receiver,args| {seen.borrow_mut().push(json!([receiver.same_object(&original),args]));Ok(text("changed"))});
let later=owner.C_zh();
let seen=trace.clone();
later.define_getter(&[101,115,99,97,108,97,116,105,111,110],move |_| {seen.borrow_mut().push(json!("next"));Ok(text("untouched"))});
let seen=trace.clone();
table.define_getter(&[101,115,99,97,108,97,116,105,111,110],move |_| { seen.borrow_mut().push(json!("first"));later.set(&[101,115,99,97,108,97,116,105,111,110],Value::Formatter(Formatter::new(|_,_|Ok(text("new second")))));Ok(Value::Formatter(callback.clone())) });
let result=owner.f_escalationDisplayReason(&[97,0,55296,55357,56832,57343],&[97,0,55296,55357,56832,57343,35,49]);
let normalized=match result {
Ok(table)=>{let entries=table.own_keys().into_iter().map(|key|match table.get(&key.0) {Ok(Value::Text(v))=>json!([key.0,v.0]),Ok(Value::Other(ported_runtime::public_types::Unknown::Undefined))=>json!([key.0,"undefined"]),_=>panic!("unexpected result")}).collect::<Vec<_>>();json!(entries)},
Err(Error::NotCallable(message))=>json!(["TypeError",message.0]),Err(Error::OutsideTextDomain)=>panic!("unexpected domain"),Err(Error::Thrown(e))=>json!(e.cause().downcast_ref::<&str>().expect("getter exception")),};
out.push(json!(["packages/sandbox/sandbox/src/locales.ts","escalationDisplayReason", normalized,*trace.borrow()]));
}
{
let realm=Modules::default();
let owner=realm.port_locales_05573c86fc16();
let trace=Rc::new(RefCell::new(Vec::<serde_json::Value>::new()));
let table = owner.C_en();
let later=owner.C_zh();
let seen=trace.clone();
later.define_getter(&[101,115,99,97,108,97,116,105,111,110],move |_| {seen.borrow_mut().push(json!("next"));Ok(text("untouched"))});
let seen=trace.clone();
table.define_getter(&[101,115,99,97,108,97,116,105,111,110],move |_| { seen.borrow_mut().push(json!("first"));Err(Error::Thrown(ported_runtime::native_callback_exception::CallbackException::new(ported_runtime::error_classes::NativeCause::new("getter"), |_| Ok(WireText(vec![]))))) });
let result=owner.f_escalationDisplayReason(&[97,0,55296,55357,56832,57343],&[97,0,55296,55357,56832,57343,35,49]);
let normalized=match result {
Ok(table)=>{let entries=table.own_keys().into_iter().map(|key|match table.get(&key.0) {Ok(Value::Text(v))=>json!([key.0,v.0]),Ok(Value::Other(ported_runtime::public_types::Unknown::Undefined))=>json!([key.0,"undefined"]),_=>panic!("unexpected result")}).collect::<Vec<_>>();json!(entries)},
Err(Error::NotCallable(message))=>json!(["TypeError",message.0]),Err(Error::OutsideTextDomain)=>panic!("unexpected domain"),Err(Error::Thrown(e))=>json!(e.cause().downcast_ref::<&str>().expect("getter exception")),};
out.push(json!(["packages/sandbox/sandbox/src/locales.ts","escalationDisplayReason", normalized,*trace.borrow()]));
}
serde_json::to_writer(std::io::stdout().lock(),&out).expect("write table comparison");
}

#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_HELPER_SOURCE() -> Value {
    const LITERAL: D = D::Object(&[("def", D::Text("const __dsh$def=(t,k,get)=>Object.defineProperty(t,k,{enumerable:true,configurable:true,get});")),
("default", D::Text("const __dsh$default=(m)=>(m&&m.__esModule&&Object.prototype.hasOwnProperty.call(m,\"default\")?m.default:m);")),
("ns", D::Text("const __dsh$ns=(m)=>(m&&m.__esModule?m:Object.assign({},m,{default:m}));")),
("exportAll", D::Text("const __dsh$exportAll=(t,m)=>{for(const k of Object.keys(m))if(k!==\"default\"&&!(k in t))__dsh$def(t,k,()=>m[k]);};")),
("dynImport", D::Text("const __dsh$dynImport=(s)=>Promise.resolve().then(()=>__dsh$ns(require(s)));"))]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_HELPER_DEPENDENCIES() -> Value {
    const LITERAL: D = D::Object(&[("exportAll", D::Array(&[D::Text("def")])),
("dynImport", D::Array(&[D::Text("ns")]))]);
    crate::data_values::instantiate_literal(&LITERAL)
}

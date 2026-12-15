import ts from 'typescript';
import {Script, createContext} from 'node:vm';
import {referenceBytes} from './reference-values.mjs';
import {rustString} from './contracts.mjs';

function shape(v){
  if(typeof v==='boolean')return v;
  if(typeof v==='string')return {text:Array.from({length:v.length},(_,i)=>v.charCodeAt(i))};
  if(typeof v!=='number')throw Error('Original data declarator did not return a primitive');
  const b=Buffer.alloc(8);b.writeDoubleBE(v);return {number:Number.isNaN(v)?'nan':b.toString('hex')};
}

export function dataFragmentReference(rows,read=referenceBytes){
  const output=[];
  for(const row of rows){
    const f=ts.createSourceFile(row.path,read(row).toString('utf8'),ts.ScriptTarget.Latest,true);
    const declarations=new Map();
    for(const s of f.statements)if(ts.isVariableStatement(s)&&(s.declarationList.flags&ts.NodeFlags.BlockScoped)===ts.NodeFlags.Const){
      for(const d of s.declarationList.declarations)if(ts.isIdentifier(d.name)&&d.initializer){
        if(declarations.has(d.name.text))throw Error('Duplicate original declaration: '+row.path+' '+d.name.text);
        declarations.set(d.name.text,d);
      }
    }
    for(const item of row.items){
      const inputs=new Set(item.inputs);
      if(!inputs.has(item.name))throw Error('Missing original result: '+row.path+' '+item.name);
      const code=[];
      for(const [name,d]of declarations)if(inputs.delete(name))code.push('const '+name+' = ('+d.initializer.getText(f)+');');
      if(inputs.size)throw Error('Missing original operand: '+row.path+' '+[...inputs].join(', '));
      code.push(item.name+';');
      const js=ts.transpileModule(code.join('\n'),{compilerOptions:{target:ts.ScriptTarget.ES2022,module:ts.ModuleKind.None,moduleDetection:ts.ModuleDetectionKind.Legacy}}).outputText;
      const ctx=createContext({}, {codeGeneration:{strings:false,wasm:false}});
      const actual=new Script(js,{filename:row.path}).runInContext(ctx,{timeout:1000});
      output.push([row.path,item.name,shape(actual)]);
    }
  }
  return output;
}

export function nativeDataFragmentProbe(rows){
  const lines=['use serde_json::{json, Value};'];
  for(const row of rows){
    if(!/^[A-Za-z_][A-Za-z_0-9]*$/.test(row.module))throw Error('Invalid data module name');
    lines.push('#[path = "../src/data_closure_fragments/'+row.module+'.rs"] mod '+row.module+';');
  }
  lines.push('fn main() {','    let mut values: Vec<Value> = Vec::new();');
  for(const row of rows)for(const item of row.items){
    if(!/^[A-Za-z_][A-Za-z_0-9]*$/.test(item.name))throw Error('Invalid data binding name');
    const get=row.module+'::C_'+item.name;
    const shape=item.type==='bool'?get:item.type==='&[u16]'?'json!({"text": '+get+'})':item.type==='f64'?
      'json!({"number": if '+get+'.is_nan() { String::from("nan") } else { format!("{:016x}", '+get+'.to_bits()) }})':null;
    if(!shape)throw Error('Unexpected data binding type');
    lines.push('    values.push(json!(['+rustString(row.path)+', '+rustString(item.name)+', '+shape+']));');
  }
  lines.push('    serde_json::to_writer(std::io::stdout().lock(), &values).expect("serialize data bindings");','}');
  return lines.join('\n')+'\n';
}

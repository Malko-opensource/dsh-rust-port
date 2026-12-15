import assert from 'node:assert/strict';
import {Script} from 'node:vm';
import ts from 'typescript';
import {z} from 'zod';
import {schemaCompiler} from './native-json-schema-language.mjs';
import {speechInputs} from './native-json-schema.mjs';
import {referenceBytes} from './reference-values.mjs';

function evaluateExpression(expr,file,context) {
  const source='('+expr.getText(file)+')';
  const js=ts.transpileModule(source,{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;
  return new Script(js,{filename:file.fileName}).runInNewContext(context,{timeout:1500});
}
function originalSchemas(row,raw) {
  const file=ts.createSourceFile(row.path,raw.toString(),ts.ScriptTarget.Latest,true);
  const {locals,compile}=schemaCompiler(file);
  const env={};
  for(const st of file.statements) {
    if(!ts.isImportDeclaration(st)||st.moduleSpecifier.text!=='zod'||st.importClause?.isTypeOnly)continue;
    const named=st.importClause?.namedBindings;
    if(named&&ts.isNamedImports(named))for(const spec of named.elements)
      if(!spec.isTypeOnly&&(spec.propertyName??spec.name).text==='z')env[spec.name.text]=z;
  }
  for(const entry of row.declarations){
    const found=[...locals].find(([d])=>d.name.text===entry.name);
    assert.ok(found&&compile(found[1])===entry.schema,entry.name);
    env[entry.name]=evaluateExpression(found[1],file,env);
  }
  return {file,env};
}
function sample(schema){
  const def=schema._zod.def;
  switch(def.type){
    case 'object': return Object.fromEntries(Object.entries(def.shape).map(([k,v])=>[k,sample(v)]));
    case 'union': return sample(def.options[0]);
    case 'array': return [sample(def.element)];
    case 'string': return 'valid-😀-text';
    case 'number': return 5;
    case 'boolean': return true;
    case 'optional':case 'nullable':case 'exact_optional':return sample(def.innerType);
    case 'null': return null;
    case 'enum': return Object.values(def.entries)[0];
    case 'literal':return def.values[0];
    default: throw Error('Unexpected original Zod sample type '+def.type);
  }
}
function variants(schema){
  const values=['null','false','-0','1e400','9007199254740993','"\\ud800"','""','{}','[]','{"__proto__":true}'];
  const valid=sample(schema);
  values.push(JSON.stringify(valid));
  if(schema._zod.def.type==='object'){
    values.push(JSON.stringify({...valid,unused:'extra'}));
    for(const k of Object.keys(valid)){
      const missing={...valid};delete missing[k];values.push(JSON.stringify(missing));
      for(const value of [null,false,0,-1,1.5,'','\udfff',{},[]])values.push(JSON.stringify({...valid,[k]:value}));
      values.push('{'+JSON.stringify(k)+':false,'+JSON.stringify(valid).slice(1));
    }
  }
  return [...new Set(values)];
}
function fnBody(file,name,context){
  const fn=file.statements.find(s=>ts.isFunctionDeclaration(s)&&s.name?.text===name);
  const js=ts.transpileModule(fn.getText(file),{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;
  return new Script(js+'\n'+name,{filename:file.fileName}).runInNewContext(context,{timeout:1500});
}
function sourceConst(file,name) {
  const decl=file.statements.filter(ts.isVariableStatement).flatMap(s=>[...s.declarationList.declarations]).find(d=>d.name.text===name);
  return evaluateExpression(decl.initializer,file,{});
}

// Inputs are JSON. Preserve negative zero while omitting an undefined
// application result member in the same way as the outgoing JSON envelope.
function wireValue(value) {
  if (Array.isArray(value)) return value.map(wireValue);
  if (value && typeof value==='object') return Object.fromEntries(Object.entries(value)
    .filter(([,member])=>member!==undefined).map(([key,member])=>[key,wireValue(member)]));
  return value;
}

export async function nativeJsonSchemaCases(rows,read=referenceBytes){
  const cases=[],expected=[],speech=[];
  for(const r of rows){
    const {file,env}=originalSchemas(r,read(r));
    for(const decl of r.declarations)for(const input of variants(env[decl.name])){
      const result=env[decl.name].safeParse(JSON.parse(input));
      cases.push({kind:'schema',path:r.path,binding:decl.name,input});
      expected.push(result.success?{success:true,data:result.data}:{success:false});
    }
    const index=speechInputs.indexOf(r.path);
    if(index>=0)speech[index]={file,env};
  }
  const [asr,tts]=speech;
  const classify=fnBody(asr.file,'classify',{...asr.env,STATUS_FAILURES:sourceConst(asr.file,'STATUS_FAILURES'),MESSAGE_LIMIT:sourceConst(asr.file,'MESSAGE_LIMIT')});
  const synthesisLimit=sourceConst(tts.file,'ERROR_BODY_LIMIT');
  const message=fnBody(tts.file,'serviceMessage',{...tts.env,Buffer,MESSAGE_LIMIT:sourceConst(tts.file,'MESSAGE_LIMIT'),ERROR_BODY_LIMIT:synthesisLimit});
  const bodies=['','not JSON','{}','null','{"text":"","duration_ms":null}','{"text":"hi","duration_ms":-0}','{"text":"\\ud800","ignored":true}',
    '{"text":null,"text":"last"}','{"text":"ok","duration_ms":1e400}','{"error":{"message":""}}','{"error":{"message":"message"},"extra":1}',
    JSON.stringify({error:{message:'a'.repeat(199)+'😀!'}})].map(s=>Buffer.from(s));
  bodies.push(Buffer.concat([Buffer.from('{"error":{"message":"'),Buffer.from([0xff]),Buffer.from('"}}')]));
  for(const bytes of bodies){
    for(const status of [200,400,401,402,404,408,413,429,503,504,599]){
      cases.push({kind:'recognition',status,bytes:[...bytes]});
      expected.push(classify(status,bytes.toString('utf8')));
    }
  }
  const prefix='{"error":{"message":"ok"}}';
  for(const n of [synthesisLimit-1,synthesisLimit,synthesisLimit+1])bodies.push(Buffer.from(prefix.padEnd(n,' ')));
  for(const bytes of bodies){
    cases.push({kind:'synthesis',bytes:[...bytes]});
    expected.push(await message({body:[bytes.subarray(0,3),bytes.subarray(3)]})??null);
  }
  return {cases,expected:expected.map(wireValue)};
}

export async function compareNativeJsonSchemas(rows,run,read=referenceBytes){
  const {cases,expected}=await nativeJsonSchemaCases(rows,read);
  const actual=await run(cases);
  assert.equal(actual.length,expected.length);
  for(const [i,result] of actual.entries()) {
    assert.deepEqual(wireValue(result),expected[i],'native JSON validation case '+i);
  }
  return {schemas:cases.filter(c=>c.kind==='schema').length,speech:cases.filter(c=>c.kind!=='schema').length};
}

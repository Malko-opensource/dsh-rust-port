import {createHash} from 'node:crypto';
import {isDeepStrictEqual} from 'node:util';
import ts from 'typescript';
import {programFor} from './remote-errors.mjs';
import {wireModuleId} from './wire-catalog.mjs';
import {bodyCompiler,need,primitive,unsupported} from './host-function-expressions.mjs';
import {hostFunctionRuntime} from './host-function-runtime.mjs';

const K=ts.SyntaxKind,F=ts.TypeFlags;
const pub=n=>n.modifiers?.some(m=>m.kind===K.ExportKeyword)??false;
const hash=s=>createHash('sha256').update(s).digest('hex');
const blob=s=>createHash('sha1').update('blob '+s.length+'\0').update(s).digest('hex');
const simpleName=s=>typeof s==='string'&&/^[A-Za-z_][\w]*$/.test(s);
function domain(t){
  need(t&&t.intrinsicName!=='error'&&!(t.flags&(F.Never|F.TypeParameter|F.Conditional|F.IndexedAccess)));
  if(t.flags&F.StringLike)return 'string';
  if(t.flags&F.NumberLike)return 'number';
  if(t.flags&F.BooleanLike)return 'boolean';
  if(t.flags&F.Undefined||t.flags&F.Void)return 'undefined';
  if(t.flags&F.Null)return 'null';
  if(t.isUnion()){const kinds=new Set(t.types.map(domain));return kinds.size===1?[...kinds][0]:'value';}
  need(t.flags&(F.Object|F.Intersection|F.Unknown|F.Any|F.NonPrimitive|F.ESSymbolLike|F.BigIntLike));
  return 'value';
}
const ins={string:'&[u16]',number:'f64',boolean:'bool'};
const outs={string:'WireText',number:'f64',boolean:'bool'};
const fromArg=(kind,arg)=>({string:'Value::Text(WireText('+arg+'.to_vec()))',number:'Value::Number('+arg+')',boolean:'Value::Boolean('+arg+')'})[kind]??arg+'.clone()';
const fromResult={string:'string(result)',number:'numeric(result)',boolean:'bool_value(result)',undefined:'if matches!(result,Value::Undefined) { Ok(result) } else { Err(EvaluationError::OutsideDomain) }',null:'if matches!(result,Value::Null) { Ok(result) } else { Err(EvaluationError::OutsideDomain) }'};
function method(n){
  return ts.isFunctionDeclaration(n)&&n.body&&n.name&&simpleName(n.name.text)&&!n.asteriskToken&&!n.typeParameters&&
    n.modifiers?.every(m=>m.kind===K.ExportKeyword);
}
function checkFunction(st,sig,checker,publicChecker,constants){
  need(!sig.typeParameters&&sig.type&&!ts.isTypePredicateNode(sig.type)&&st.parameters.length===sig.parameters.length);
  const primitiveOnly=t=>[K.StringKeyword,K.NumberKeyword,K.BooleanKeyword].includes(t?.kind);
  const result=domain(publicChecker.getTypeAtLocation(sig.type)), parameters=[];
  for(const [i,p]of st.parameters.entries()){
    const s=sig.parameters[i];need(ts.isIdentifier(p.name)&&p.name.text!=='this'&&simpleName(p.name.text)&&!p.modifiers&&!p.dotDotDotToken&&
      ts.isIdentifier(s.name)&&s.name.text===p.name.text&&s.type&&!s.dotDotDotToken&&!!(p.questionToken||p.initializer)===!!s.questionToken);
    const d=domain(publicChecker.getTypeAtLocation(s.type)),arg='arg'+i,kind=s.questionToken?'value':d;
    parameters.push({name:p.name.text,type:s.type.getText(),domain:kind,optional:!!s.questionToken,rust:ins[kind]??'&Value',input:fromArg(kind,arg)});
  }
  need(new Set(parameters.map(p=>p.name)).size===parameters.length);
  const lowered=bodyCompiler(st,checker,constants,parameters),name=st.name.text;
  const code=['pub fn f_'+name+'('+parameters.map((p,i)=>'arg'+i+': '+p.rust).join(', ')+') -> Result<'+(outs[result]??'Value')+', EvaluationError> {',
    '    let result = (|| -> Result<Value, EvaluationError> {',...lowered.lines.map(s=>'        '+s),'    })()?;',
    '    '+(fromResult[result]??'Ok(result)'),' }'].join('\n');
  return {code,item:{name,rustName:'f_'+name,parameters:parameters.map(({input,...p})=>p),result,resultType:sig.type.getText(),rustResult:outs[result]??'Value',
    sourceRange:[st.getStart(),st.end],signatureRange:[sig.getStart(),sig.end],operations:lowered.operations,
    fullPrimitiveDomain:lowered.fullDomain&&primitiveOnly(sig.type)&&sig.parameters.every(s=>!s.questionToken&&primitiveOnly(s.type))}};
}
export function hostFunctionBodies(sources,hostDeclarations,eligible,successfulProjects,{occupied=new Map(),packages=new Map()}={}){
  const configs=new Map(successfulProjects.map(p=>[p.path,p.gitBlob]));
  const decls=new Map(hostDeclarations.map(r=>[r.path,r.declaration])),originals=new Map(),records=new Map();
  for(const row of hostDeclarations){
    if(!eligible.has(row.path)||!sources.has(row.path))continue;const raw=Buffer.from(sources.get(row.path));
    if(records.has(row.path)||row.sourceBlob!==blob(raw)||!/^[a-f0-9]{40}$/.test(row.configBlob)||configs.get(row.project)!==row.configBlob)
      throw Error('Stale original host source/project '+row.path);
    const f=ts.createSourceFile(row.path,raw.toString(),ts.ScriptTarget.Latest,true);
    if(f.parseDiagnostics.length||!ts.isExternalModule(f)||!f.statements.some(s=>method(s)&&pub(s)&&!occupied.get(row.path)?.has(s.name.text)))continue;
    originals.set(row.path,f);records.set(row.path,row);
  }
  const inputs=new Map([...decls,...sources]),program=programFor(decls,packages,[...originals.keys()]),publicChecker=program.getTypeChecker();
  const implementation=programFor(inputs,packages,[...originals.keys()]),checker=implementation.getTypeChecker();
  const modules=[],files=new Map();let candidates=0,skippedOwners=0;
  for(const path of originals.keys()){
    const file=implementation.getSourceFile('/pinned-port/'+path);
    const row=records.get(path),decl=program.getSourceFile('/pinned-port/'+path);if(!decl||decl.parseDiagnostics.length)continue;
    const signatures=new Map(),constants=new Map(),functions=new Map();
    for(const st of decl.statements)if(pub(st)&&ts.isFunctionDeclaration(st)&&st.name){
      signatures.set(st.name.text,signatures.has(st.name.text)?null:st);
    }
    for(const st of file.statements)if(ts.isVariableStatement(st)&&(st.declarationList.flags&ts.NodeFlags.BlockScoped)===ts.NodeFlags.Const){
      for(const d of st.declarationList.declarations){const lit=primitive(d.initializer);if(lit&&ts.isIdentifier(d.name))constants.set(d,lit);}
    }
    for(const st of file.statements){
      if(!method(st)||!pub(st))continue;const name=st.name.text,sig=signatures.get(name);if(!sig)continue;
      if(occupied.get(path)?.has(name)){skippedOwners++;continue;}
      candidates++;
      try{functions.set(name,checkFunction(st,sig,checker,publicChecker,constants));}
      catch(e){if(e!==unsupported)throw e;}
    }
    if(!functions.size)continue;
    // This pass owns callable bodies after ESM initialization. Whole-module
    // ownership also requires an independent proof of all exports and augmentations.
    const whole=false,module=wireModuleId(path),target='runtime/src/host_function_bodies/'+module+'.rs';
    files.set(target,'#![allow(non_snake_case, unused_parens, unused_variables, unused_mut, clippy::needless_return)]\nuse super::*;\n\n'+[...functions.values()].map(r=>r.code).join('\n\n')+'\n');
    modules.push({path,module,target,whole,gitBlob:row.sourceBlob,project:row.project,configBlob:row.configBlob,declarationHash:hash(row.declaration),
      domain:'original project signature; ordinary own data records, arrays and primitives after initialization',functions:[...functions.values()].map(r=>r.item)});
  }
  modules.sort((a,b)=>a.path<b.path?-1:a.path>b.path?1:0);
  files.set('runtime/src/host_function_bodies/mod.rs','#![allow(dead_code)]\n'+hostFunctionRuntime+modules.map(r=>'pub mod '+r.module+';').join('\n')+'\n');
  return {modules,files,coverage:{candidates,skippedOwners,modules:modules.length,whole:modules.filter(r=>r.whole).length,
    functions:modules.reduce((n,r)=>n+r.functions.length,0)}};
}

// Rebuild published bodies and verify original byte ranges, public signatures and all native bytes.
// Reuse the complete pinned build resolver when full input maps are available. For a compact replay,
// saved original snapshots may be paired with the complete project declaration graph.
export function verifyHostFunctionBodies(rows,hostDeclarations,successfulProjects,readOriginal,readTarget,
    {packages=new Map(),sources=new Map()}={}) {
  const originals=new Map(sources),occupied=new Map(),eligible=new Set();
  for(const row of rows){
    if(eligible.has(row.path))throw Error('Duplicate published host path '+row.path);
    eligible.add(row.path);
    const raw=Buffer.from(readOriginal(row)), names=new Set(row.functions.map(r=>r.name));
    if(names.size!==row.functions.length||blob(raw)!==row.gitBlob)throw Error('Invalid published host source '+row.path);
    originals.set(row.path,raw);
    const file=ts.createSourceFile(row.path,raw.toString(),ts.ScriptTarget.Latest,true);
    occupied.set(row.path,new Set(file.statements.filter(st=>method(st)&&!names.has(st.name.text)).map(st=>st.name.text)));
  }
  const rebuilt=hostFunctionBodies(originals,hostDeclarations,eligible,successfulProjects,{packages,occupied});
  if(rebuilt.modules.length!==rows.length)throw Error('Missing verified host function module');
  const byPath=new Map(rows.map(r=>[r.path,r]));
  for(const rebuiltRow of rebuilt.modules){
    const row=byPath.get(rebuiltRow.path);
    if(!row||Object.keys(rebuiltRow).some(k=>!isDeepStrictEqual(row[k],rebuiltRow[k])))
      throw Error('Published host function proof mismatch '+rebuiltRow.path);
  }
  for(const [target,code]of rebuilt.files)if(Buffer.from(readTarget(target)).toString()!==code)throw Error('Host function Rust mismatch '+target);
  return {bodies:rebuilt.coverage.functions,sources:rebuilt.modules.length};
}

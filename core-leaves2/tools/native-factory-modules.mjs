import {createHash} from 'node:crypto';
import {posix} from 'node:path';
import ts from 'typescript';
import {rustString as quote} from './contracts.mjs';
import {units} from './language.mjs';
import {factoryRegistrationTables} from './native-factory-tables.mjs';

const K = ts.SyntaxKind;
const no = Symbol('unsupported runtime statement');
function need(value) { if (!value) throw no; return value; }
const publicName = n => n.modifiers?.some(m=>m.kind===K.ExportKeyword);
const bytes = s => '&['+units(s).join(', ')+']';
const nameOf = n => n && (ts.isIdentifier(n)||ts.isStringLiteral(n)) ? n.text : undefined;
const flags = n => n.modifiers ?? [];
const hash = b => createHash('sha256').update(b).digest('hex');
const blob = b => createHash('sha1').update('blob '+b.length+'\0').update(b).digest('hex');
function unwrap(n) {
  while (n && (ts.isAsExpression(n)||ts.isParenthesizedExpression(n)||ts.isSatisfiesExpression(n)||ts.isTypeAssertionExpression(n))) n=n.expression;
  return n;
}
const identifier = n => n && ts.isIdentifier(n) ? n.text : undefined;
const call = (n,name,count) => n && ts.isCallExpression(n) && !n.questionDotToken && identifier(n.expression)===name && n.arguments.length===count;
function namedCall(n,base,member,count) {
  return n && ts.isCallExpression(n) && !n.questionDotToken && n.arguments.length===count &&
    ts.isPropertyAccessExpression(n.expression) && !n.expression.questionDotToken &&
    identifier(n.expression.expression)===base && n.expression.name.text===member;
}
function constant(s) {
  need(ts.isVariableStatement(s) && s.declarationList.flags & ts.NodeFlags.Const && s.declarationList.declarations.length===1);
  const d=s.declarationList.declarations[0];
  return {name:need(identifier(d.name)),value:need(d.initializer)};
}
function args(fn,kind) {
  need(!fn.asteriskToken && !flags(fn).some(m=>![K.ExportKeyword,K.DefaultKeyword].includes(m.kind)));
  const names=fn.parameters.map(p=>{
    need(!p.initializer&&!p.dotDotDotToken&&!p.questionToken&&!p.modifiers && (!kind||p.type?.kind===kind));
    return need(identifier(p.name));
  });
  need(new Set(names).size===names.length && !names.includes('this'));
  return names;
}
function exactReturn(fn) {
  const body=fn.body?.statements;
  need(body?.length===1 && ts.isReturnStatement(body[0]));
  return need(unwrap(body[0].expression));
}

// The callable factory must close over the exact two lexical parameters. Its
// error builder is proved independently, including the observable log-before-new order.
function recipe(p,f) {
  need(f.statements.length===3);
  const functions=f.statements.filter(ts.isFunctionDeclaration), values=f.statements.filter(ts.isVariableStatement);
  need(functions.length===2&&values.length===1&&functions.every(publicName)&&!publicName(values[0]));
  const code=constant(values[0]);need(ts.isStringLiteral(code.value));
  const producer=need(functions.find(n=>n.body?.statements.length===3)), factory=need(functions.find(n=>n!==producer));
  const sourceNames=[code.name,producer.name?.text,factory.name?.text];
  need(sourceNames.every(Boolean)&&new Set(sourceNames).size===3);
  const ep=args(producer,K.StringKeyword),fp=args(factory,K.StringKeyword);
  need(ep.length===2 && fp.length===2);
  const [make,log,ret]=producer.body.statements, message=constant(make);
  need(new Set([...ep,message.name]).size===3);
  const forbidden=['Object','console','Error'];
  need([...sourceNames,...ep,message.name].every(n=>!forbidden.includes(n)));
  need(![...ep,message.name].includes(code.name));
  const template=message.value;need(ts.isTemplateExpression(template));
  const fragments=[template.head.text],refs=[];
  for(const part of template.templateSpans){
    const index=ep.indexOf(identifier(part.expression));need(index>=0);refs.push(index);fragments.push(part.literal.text);
  }
  need(ts.isExpressionStatement(log)&&namedCall(log.expression,'console','error',1)&&identifier(log.expression.arguments[0])===message.name);
  const assign=ret.expression;
  need(ts.isReturnStatement(ret)&&namedCall(assign,'Object','assign',2));
  const [error,props]=assign.arguments;need(ts.isNewExpression(error)&&identifier(error.expression)==='Error'&&error.arguments?.length===1&&identifier(error.arguments[0])===message.name);
  need(ts.isObjectLiteralExpression(props)&&props.properties.length===1&&ts.isPropertyAssignment(props.properties[0]));
  const field=need(nameOf(props.properties[0].name));need(!['__proto__','message','stack','name'].includes(field) && field.isWellFormed());
  need(identifier(props.properties[0].initializer)===code.name);
  const closure=exactReturn(factory);need(ts.isFunctionExpression(closure)&&closure.name&&args(closure).length===0 && closure.body.statements.length===1);
  const statement=closure.body.statements[0], inv=statement.expression;
  need(ts.isThrowStatement(statement)&&call(inv,producer.name.text,2)&&inv.arguments.every((a,i)=>identifier(a)===fp[i]));
  need(!fp.includes(producer.name.text)&&!fp.includes(closure.name.text)&&closure.name.text!==producer.name.text);
  const module=moduleName(p),spec='Recipe { message: &['+fragments.map(bytes).join(', ')+'], substitutions: &['+refs.join(', ')+
    '], field: '+quote(field)+', value: '+bytes(code.value.text)+', closure_name: '+quote(closure.name.text)+' }';
  const entries=[...[factory,producer].map((fn,i)=>[fn.name.text,{kind:i?'error':'factory',code:'E::'+(i?'ErrorProducer':'Factory')+
    '('+quote(fn.name.text)+', &RECIPE)'}]),[code.name,{kind:'text',code:'E::Text('+bytes(code.value.text)+')'}]];
  return {path:p,module,extra:'static RECIPE: Recipe = '+spec+';\n',entries,deps:[],
    names:f.statements.filter(ts.isFunctionDeclaration).map(f=>[f.name.text,f.name.text]),kind:'factory-provider'};
}

const moduleName=p=>'factory_'+hash(p).slice(0,16);
const fieldKey=n=>{const key=nameOf(n);need(typeof key==='string'&&key.isWellFormed()&&key!=='__proto__');return key;};
function relative(p,spec) {
  need(spec.startsWith('.'));
  return posix.normalize(posix.join(posix.dirname(p),spec)).replace(/\.js$/,'.ts');
}
function initializer(p,f,available) {
  const locals=new Map(),imports=new Map(),out=[],deps=[],entries=[],ops=[];
  const topNames=new Set();
  for(const s of f.statements){
    if (s.name) topNames.add(s.name.text);
    for (const d of s.declarationList?.declarations??[]) topNames.add(d.name.text);
    if (s.importClause?.name) topNames.add(s.importClause.name.text);
    for (const e of s.importClause?.namedBindings?.elements??[]) topNames.add(e.name.text);
  }
  function bind(name,v,isPublic=false) {
    need(!locals.has(name)&&!imports.has(name));locals.set(name,v);entries.push([name,v]);
    if(isPublic)out.push([name,name]);
  }
  function lookup(name) {
    if(locals.has(name))return {kind:locals.get(name).kind,code:'E::Local('+quote(name)+')'};
    return need(imports.get(name));
  }
  function object(n) {
    need(ts.isObjectLiteralExpression(n));const keys=new Set();
    return n.properties.map(pr=>{
      need(ts.isPropertyAssignment(pr)||ts.isShorthandPropertyAssignment(pr));need(!pr.objectAssignmentInitializer);
      const key=fieldKey(pr.name);need(!keys.has(key));keys.add(key);
      return [key,expr(pr.initializer??pr.name)];
    });
  }
  function members(pairs){return '&['+pairs.map(([k,v])=>'('+quote(k)+', '+v.code+')').join(', ')+']';}
  function expr(node) {
    const n=need(unwrap(node));
    if(ts.isStringLiteralLike(n))return {kind:'text',code:'E::Text('+bytes(n.text)+')'};
    if(ts.isNumericLiteral(n)){const bits=Buffer.alloc(8);bits.writeDoubleBE(Number(n.text));return {kind:'number',code:'E::Number(f64::from_bits(0x'+bits.toString('hex')+'))'};}
    if(n.kind===K.TrueKeyword||n.kind===K.FalseKeyword)return {kind:'bool',code:'E::Bool('+(n.kind===K.TrueKeyword)+')'};
    if(n.kind===K.NullKeyword)return {kind:'null',code:'E::Null'};
    if(identifier(n)==='undefined'&&!topNames.has('undefined'))return {kind:'undefined',code:'E::Undefined'};
    if(ts.isIdentifier(n))return lookup(n.text);
    if(ts.isObjectLiteralExpression(n))return {kind:'object',code:'E::Object('+members(object(n))+')'};
    if(namedCall(n,'Object','assign',2)&&!topNames.has('Object')) {
      const base=expr(n.arguments[0]),props=object(n.arguments[1]);
      need(base.kind==='callable' && props.every(([k])=>!['prototype','length','name','arguments','caller'].includes(k)));
      return {kind:'callable',code:'E::Assign(&'+base.code+', '+members(props)+')'};
    }
    need(ts.isCallExpression(n)&&!n.questionDotToken&&n.arguments.length===2);
    const owner=expr(n.expression),a=expr(n.arguments[0]),b=expr(n.arguments[1]);
    need(owner.kind==='factory'&&a.kind==='text'&&b.kind==='text');
    ops.push('invoke');
    return {kind:'callable',code:'E::Invoke(&'+owner.code+', &'+a.code+', &'+b.code+')'};
  }
  for(const s of f.statements) {
    if(ts.isTypeAliasDeclaration(s)||ts.isInterfaceDeclaration(s)){need(!publicName(s));continue;}
    if(ts.isImportDeclaration(s)){
      need(!s.attributes);const clause=s.importClause;if(clause?.isTypeOnly)continue;
      const dependency=relative(p,s.moduleSpecifier.text),owner=need(available.get(dependency));
      need(clause&&!clause.name&&clause.namedBindings&&ts.isNamedImports(clause.namedBindings));
      if(!deps.includes(dependency))deps.push(dependency);
      for(const i of clause.namedBindings.elements.filter(i=>!i.isTypeOnly)){
        const n=i.name.text,key=(i.propertyName??i.name).text,binding=need(owner.names.find(([pub])=>pub===key));
        const v=need(owner.entries.find(([local])=>local===binding[1]))[1];
        need(!imports.has(n)&&!locals.has(n));imports.set(n,{kind:v.kind,code:'E::External('+quote(dependency)+', '+quote(key)+')'});
      }
      continue;
    }
    if(ts.isVariableStatement(s)){
      need(!flags(s).some(x=>x.kind!==K.ExportKeyword));const d=constant(s);bind(d.name,expr(d.value),publicName(s));continue;
    }
    if(ts.isFunctionDeclaration(s)){
      need(s.name&&args(s).length===0&&s.body?.statements.length===1&&!flags(s).some(x=>x.kind!==K.ExportKeyword));
      const statement=s.body.statements[0];need(ts.isThrowStatement(statement));
      const c=statement.expression;need(ts.isCallExpression(c)&&c.arguments.length===2&&!c.questionDotToken);
      const callee=expr(c.expression),argv=c.arguments.map(expr);
      need(callee.kind==='error'&&argv.every(a=>a.kind==='text'));
      bind(s.name.text,{kind:'callable',code:'E::DirectRefusal('+quote(s.name.text)+', &'+callee.code+', &'+argv[0].code+', &'+argv[1].code+')'},publicName(s));
      ops.push('capture-error');continue;
    }
    if(ts.isExportAssignment(s)&&!s.isExportEquals){bind('default',expr(s.expression),true);continue;}
    if(ts.isExportDeclaration(s)&&!s.moduleSpecifier&&!s.isTypeOnly&&s.exportClause&&ts.isNamedExports(s.exportClause)){
      for(const pr of s.exportClause.elements){
        need(!pr.isTypeOnly);const key=(pr.propertyName??pr.name).text;need(locals.has(key));out.push([pr.name.text,key]);
      }
      continue;
    }
    throw no;
  }
  need(deps.length&&out.length&&new Set(out.map(e=>e[0])).size===out.length);
  return {path:p,module:moduleName(p),extra:'',entries,names:out,deps,ops,kind:'closure-module'};
}
function emit(row) {
  return 'use crate::factory_bindings::{Definition, Expr as E'+(row.extra?', Recipe':'')+'};\n'+row.extra+
    'pub static DEFINITION: Definition = Definition {\n    path: '+quote(row.path)+',\n    imports: &['+row.deps.map(quote).join(', ')+'],\n    bindings: &[\n'+
    row.entries.map(([k,v])=>'        ('+quote(k)+', '+v.code+'),').join('\n')+'\n    ],\n    exports: &['+
    row.names.map(([k,id])=>'('+quote(k)+', '+quote(id)+')').join(', ')+'],\n};\n';
}

export function nativeFactoryModules(sources, eligible) {
  const files=new Map(), creators=new Map(), parsed=new Map();
  for(const p of eligible) {
    const raw=sources.get(p);if(!raw)continue;
    const f=ts.createSourceFile(p,raw.toString('utf8'),ts.ScriptTarget.Latest,true);
    if(f.parseDiagnostics.length)continue;
    parsed.set(p,f);
    try{creators.set(p,recipe(p,f));}catch(e){if(e!==no)throw e;}
  }
  let changed=true;
  while(changed){
    changed=false;
    for(const [p,f]of parsed){
      if(creators.has(p))continue;
      try{creators.set(p,initializer(p,f,creators));changed=true;}catch(e){if(e!==no)throw e;}
    }
  }
  const modules=[...creators.values()].sort((a,b)=>a.path<b.path?-1:a.path>b.path?1:0).map(row=>{
    const target='runtime/src/factory_modules/'+row.module+'.rs';
    files.set(target,emit(row));
    return {path:row.path,gitBlob:blob(sources.get(row.path)),target,module:row.module,whole:true,kind:row.kind,
      dependencies:row.deps,exports:row.names.map(([name,local])=>({name,local})),bindings:row.entries.map(([name,v])=>({name,kind:v.kind})),
      operations:row.ops??[]};
  });
  const tables=factoryRegistrationTables(sources,parsed,creators);
  files.set('runtime/src/factory_modules/mod.rs','use crate::factory_bindings::Definition;\n'+modules.map(r=>'pub mod '+r.module+';').join('\n')+
    '\npub fn definition(path: &str) -> Option<&\'static Definition> {\n    match path {\n'+modules.map(r=>'        '+quote(r.path)+' => Some(&'+r.module+'::DEFINITION),').join('\n')+
    '\n        _ => None,\n    }\n}\n'+
    'pub fn registered_path(registry: &str, specifier: &str) -> Option<&\'static str> {\n    match (registry, specifier) {\n'+
    tables.flatMap(r=>r.entries.map(({specifier,path})=>'        ('+quote(r.path)+', '+quote(specifier)+') => Some('+quote(path)+'),')).join('\n')+
    '\n        _ => None,\n    }\n}\n');
  return {modules,files,tables};
}

export function nativeFactorySourcePaths(modules,tables) {
  return [...new Set([...modules.map(r=>r.path),...tables.flatMap(r=>[r.path,...r.evidence.map(v=>v.path),...r.uses.map(v=>v.path)])])].sort();
}

export function verifyNativeFactoryModules(modules,tables,inputs,read,readTarget) {
  const tracked=new Map(inputs.map(i=>[i.path,i]));
  const paths=nativeFactorySourcePaths(modules,tables);
  if(tracked.size!==inputs.length||tracked.size!==paths.length||paths.some(p=>!tracked.has(p)))throw Error('Factory module source inventory differs');
  const sources=new Map(paths.map(p=>{
    const bytes=Buffer.from(read(tracked.get(p)));
    if(blob(bytes)!==tracked.get(p).gitBlob)throw Error('Factory module source changed '+p);
    return [p,bytes];
  }));
  const eligible=new Set([...modules.map(r=>r.path),...tables.flatMap(r=>[r.path,...r.uses.map(v=>v.path)])]);
  const replay=nativeFactoryModules(sources,eligible);
  if(modules.length!==replay.modules.length||tables.length!==replay.tables.length)throw Error('Factory module/table inventory differs');
  function compare(rows,truth) {
    for(let i=0;i<truth.length;i++)for(const key of Object.keys(truth[i]))
      if(JSON.stringify(rows[i][key])!==JSON.stringify(truth[i][key]))throw Error('Factory proof mismatch '+truth[i].path+' '+key);
  }
  compare(modules,replay.modules);compare(tables,replay.tables);
  for(const [path,rust]of replay.files)if(!Buffer.from(readTarget(path)).equals(Buffer.from(rust)))throw Error('Factory Rust mismatch '+path);
  return {modules:modules.length,publicValues:modules.reduce((n,r)=>n+r.exports.length,0),tables:tables.length,
    routes:tables.reduce((n,r)=>n+r.entries.length,0),uses:tables.reduce((n,r)=>n+r.uses.length,0)};
}

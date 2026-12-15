import ts from 'typescript';
import {units} from './language.mjs';
import {nominalFamily,proof,unrepresented,isPublic,plain} from './public-type-graph.mjs';
import {wireModuleId} from './wire-catalog.mjs';
import {applyTemplate} from './public-type-templates.mjs';
import {recordTransform} from './public-record-transform.mjs';

const K=ts.SyntaxKind;
export const key=(p,n)=>p+'\0'+n;
export const id=(n,s)=>n&&ts.isIdentifier(n)&&n.text===s;
export const abs=s=>s?.replaceAll('super::','crate::public_types::');
export const wire='crate::wire::WireText';
export const lit=s=>'crate::wire::WireText(vec!['+units(s).join(',')+'])';
const reference=t=>t&&ts.isTypeReferenceNode(t)&&ts.isIdentifier(t.typeName);
const primitive=t=>({[K.StringKeyword]:wire,[K.NumberKeyword]:'f64',[K.UnknownKeyword]:'crate::public_types::Unknown',[K.BooleanKeyword]:'bool',[K.VoidKeyword]:'()'})[t?.kind];
const sub=(s,x)=>s?.replace(/\bP_(\d+)\b/g,(_,n)=>proof(x[n]).rust);
function parts(s){
  const start=s.indexOf('<');if(start<0||!s.endsWith('>'))return;const args=[];let depth=0,begin=start+1;
  for(let i=begin;i<s.length-1;i++){if(s[i]==='<')depth++;else if(s[i]==='>')depth--;else if(s[i]===','&&!depth){args.push(s.slice(begin,i).trim());begin=i+1;}}
  if(depth)return;args.push(s.slice(begin,-1).trim());return {name:s.slice(0,start),args};
}
function types(c){
  const byRust=new Map();for(const v of c.bodyTypes.values())byRust.set(abs(v.rust),v);
  for(const m of c.modules.values())for(const v of m.types)if(!byRust.has(abs(v.rust))||v.fields)byRust.set(abs(v.rust),v);
  function value(rust,seen=new Set()){
    rust=abs(rust);const found=byRust.get(rust);
    if(found)return {...found,rust};
    const p=parts(rust),open=p&&byRust.get(p.name);
    if(open?.parameters&&p.args.length===open.parameters.length&&!seen.has(rust)){
      const args=p.args.map(a=>value(a,new Set(seen).add(rust))),env=new Map(open.parameters.map((v,i)=>[v.name,args[i]]));
      const out=applyTemplate(open,env);return {...out,rust,fields:out.fields};
    }
    return {rust};
  }
  function canon(rust,seen=new Set()){
    rust=abs(rust);if(seen.has(rust))throw unrepresented;
    const next=new Set(seen).add(rust),v=byRust.get(rust);
    if(v?.targetRust&&!v.parameters&&abs(v.targetRust)!==rust)return canon(v.targetRust,next);
    const p=parts(rust),open=p&&byRust.get(p.name);
    if(open?.targetRust&&open.parameters?.length===p.args.length)return canon(sub(open.targetRust,p.args.map(rust=>({rust}))),next);
    return p?p.name+'<'+p.args.map(a=>canon(a,next)).join(', ')+'>':rust;
  }
  return {value,canon};
}
function control(ctx,f,t){
  const param=f.typeParameters?.[0];proof(param&&f.typeParameters.length===1&&param.constraint?.kind===K.StringKeyword&&!param.default&&!param.modifiers);
  proof(reference(t)&&t.typeArguments?.length===1&&reference(t.typeArguments[0])&&id(t.typeArguments[0].typeName,param.name.text)&&!t.typeArguments[0].typeArguments);
  const family=nominalFamily(ctx.g,ctx.checked(t.typeName));for(const p of family.owners)ctx.deps.add(p);return family;
}
function errorMessage(ctx,f,s){
  if(ts.isBlock(s)){proof(s.statements.length===1);s=s.statements[0];}
  proof(ts.isThrowStatement(s));const e=s.expression;proof(ts.isNewExpression(e)&&id(e.expression,'Error')&&!ctx.g.file(ctx.path).locals.has('Error')&&!f.parameters.some(p=>p.name.text==='Error')&&e.arguments?.length===1&&!e.typeArguments);
  const message=e.arguments[0];if(ts.isStringLiteralLike(message))return lit(message.text);
  proof(ts.isTemplateExpression(message));const pieces=[message.head.text];
  for(const span of message.templateSpans){const i=f.parameters.findIndex(p=>id(span.expression,p.name.text));proof(i>=0&&f.parameters[i].type.kind===K.StringKeyword);pieces.push(i,span.literal.text);}
  return '{let mut text=Vec::new();'+pieces.map(v=>typeof v==='number'?'text.extend_from_slice(&a'+v+'.0);':'text.extend_from_slice(&['+units(v).join(',')+']);').join('')+'crate::wire::WireText(text)}';
}
function condition(ctx,f,n){
  const a=f.parameters[0].name.text,type=f.parameters[0].type.kind;
  if(ts.isParenthesizedExpression(n))return condition(ctx,f,n.expression);
  if(ts.isPrefixUnaryExpression(n)&&n.operator===K.ExclamationToken)return '!('+condition(ctx,f,n.operand)+')';
  if(ts.isCallExpression(n)){
    proof(!n.typeArguments&&!n.questionDotToken&&n.arguments.length===1&&id(n.arguments[0],a)&&ts.isPropertyAccessExpression(n.expression)&&
      id(n.expression.expression,'Number')&&!ctx.g.file(ctx.path).locals.has('Number')&&!f.parameters.some(p=>p.name.text==='Number')&&n.expression.name.text==='isSafeInteger'&&type===K.NumberKeyword);
    return '(a0.is_finite() && a0.trunc()==a0 && a0.abs()<=9007199254740991.0)';
  }
  proof(ts.isBinaryExpression(n));const op=n.operatorToken.kind;
  if(op===K.BarBarToken||op===K.AmpersandAmpersandToken)return '('+condition(ctx,f,n.left)+(op===K.BarBarToken?' || ':' && ')+condition(ctx,f,n.right)+')';
  const cmp=({[K.EqualsEqualsEqualsToken]:'==',[K.ExclamationEqualsEqualsToken]:'!=',[K.GreaterThanToken]:'>',[K.LessThanToken]:'<',[K.GreaterThanEqualsToken]:'>=',[K.LessThanEqualsToken]:'<='})[op];proof(cmp&&ts.isNumericLiteral(n.right));
  const num=Number(n.right.text);proof(Number.isSafeInteger(num)&&num>=0);
  if(type===K.NumberKeyword){proof(id(n.left,a));return '(a0'+cmp+num+'f64)';}
  proof(type===K.StringKeyword&&ts.isPropertyAccessExpression(n.left)&&!n.left.questionDotToken&&id(n.left.expression,a)&&n.left.name.text==='length');return '((a0.0.len() as u64)'+cmp+num+'u64)';
}
function guard(ctx,f){
  proof(f.parameters.length===2&&f.parameters[1].type.kind===K.StringKeyword&&f.body.statements.length===2);
  const family=control(ctx,f,f.type),[s,ret]=f.body.statements,v=f.parameters[0];proof(ts.isIfStatement(s)&&!s.elseStatement&&ts.isReturnStatement(ret)&&ret.expression);
  const message=errorMessage(ctx,f,s.thenStatement),native='crate::brand::Branded'+family.primitive+'<Marker>';
  const params=[primitive(v.type),wire];let input,check,ok,deps=[];
  if(ts.isAsExpression(ret.expression)){
    const cast=ret.expression;proof(id(cast.expression,v.name.text)&&control(ctx,f,cast.type).family===family.family);
    proof((family.primitive==='String'?K.StringKeyword:K.NumberKeyword)===v.type.kind);
    input=family.primitive==='String'?'&'+wire:'f64';check=condition(ctx,f,s.expression);ok='crate::brand::Branded::new('+(family.primitive==='String'?'a0.clone()':'a0')+')';
    return {kind:'nominal-validator',role:family.family,primitive:family.primitive,params,result:native,
      body:'<Marker>(a0:'+input+',a1:&'+wire+')->Result<'+native+',super::Rejection>{ if '+check+' {return Err(super::Rejection{name:"Error",message:'+message+'})} Ok('+ok+') }'};
  }
  const cond=s.expression;
  proof(family.primitive==='String'&&v.type.kind===K.UnknownKeyword&&ts.isBinaryExpression(cond)&&cond.operatorToken.kind===K.ExclamationEqualsEqualsToken&&ts.isTypeOfExpression(cond.left)&&id(cond.left.expression,v.name.text)&&ts.isStringLiteral(cond.right)&&cond.right.text==='string');
  const call=ret.expression;proof(ts.isCallExpression(call)&&ts.isIdentifier(call.expression)&&!call.questionDotToken&&call.arguments.length===2&&id(call.arguments[0],v.name.text)&&id(call.arguments[1],f.parameters[1].name.text)&&call.typeArguments?.length===1&&reference(call.typeArguments[0])&&id(call.typeArguments[0].typeName,f.typeParameters[0].name.text));
  const owner=ctx.owner(call.expression);proof(owner?.kind==='nominal-validator'&&owner.role===family.family&&owner.params[0]===wire);deps.push(owner.path);
  return {kind:'nominal-type-guard',role:family.family,primitive:family.primitive,params,result:native,callees:[owner.name],dependencies:deps,
    body:'<Marker>(a0:&crate::public_types::Unknown,a1:&'+wire+')->Result<'+native+',super::Rejection>{match a0{crate::public_types::Unknown::Text(value)=>'+owner.fn+'::<Marker>(value,a1),_=>Err(super::Rejection{name:"Error",message:'+message+'})}}'};
}
function wrapper(ctx,f){
  proof(!f.typeParameters&&f.parameters.length===1&&f.body.statements.length===1);const s=f.body.statements[0];
  proof(ts.isReturnStatement(s)&&s.expression&&ts.isCallExpression(s.expression));const call=s.expression;proof(ts.isIdentifier(call.expression)&&!call.questionDotToken&&call.arguments.length===2&&id(call.arguments[0],f.parameters[0].name.text)&&ts.isStringLiteralLike(call.arguments[1])&&call.typeArguments?.length===1&&ts.isLiteralTypeNode(call.typeArguments[0])&&ts.isStringLiteral(call.typeArguments[0].literal));
  const owner=ctx.owner(call.expression),out=ctx.type(f.type),arg=ctx.type(f.parameters[0].type),nom=out.nominal;
  proof(owner?.kind==='nominal-validator'&&nom?.family===owner.role&&nom.label===call.typeArguments[0].literal.text&&nom.primitive===owner.primitive);
  const same=arg.rust===owner.params[0];proof(same||arg.nominal?.primitive===nom.primitive);
  const number=nom.primitive==='Number',take=number?(same?'a0':'*a0.value()'):(same?'a0':'a0.value()');
  return {kind:'nominal-call',params:[arg.rust],result:out.rust,nominal:nom,callees:[owner.name],role:nom.family,dependencies:[owner.path],
    body:'(a0:'+(number&&same?'':'&')+arg.rust+')->Result<'+out.rust+',super::Rejection>{'+owner.fn+'::<'+nom.marker+'>('+take+',&'+lit(call.arguments[1].text)+')}'};
}
function dictionary(ctx,f){
  const ps=f.parameters,p=f.typeParameters?.[0];proof(p&&!p.constraint&&!p.default&&!p.modifiers&&f.typeParameters.length===1&&ps.length>=3&&f.body.statements.length===1);
  function dict(t,source,seen=new Set()){
    proof(t&&!seen.has(t));if(reference(t)&&t.typeName.text==='Readonly'&&!ctx.g.file(source).locals.has('Readonly')){proof(t.typeArguments?.length===1);return {...dict(t.typeArguments[0],source,new Set(seen).add(t)),readonly:true};}
    if(reference(t)&&t.typeName.text==='Record'&&!ctx.g.file(source).locals.has('Record')){proof(t.typeArguments?.length===2&&t.typeArguments[0].kind===K.StringKeyword);
      const v=t.typeArguments[1];return {value:v.kind===K.UnknownKeyword?'crate::public_types::Unknown':reference(v)&&v.typeName.text===p.name.text&&source===ctx.path?'T':proof(false),readonly:false};}
    proof(reference(t)&&!t.typeArguments);const d=ctx.checked(t.typeName,source);proof(ts.isTypeAliasDeclaration(d.node)&&!d.node.typeParameters);return dict(d.node.type,d.path,new Set(seen).add(t));
  }
  const map=dict(ps[0].type,ctx.path),mapName='crate::public_types::'+(map.readonly?'ReadonlyDictionary':'Dictionary')+'<'+map.value+'>',names=ps.map(p=>p.name.text),s=f.body.statements[0];proof(ps[1].type.kind===K.StringKeyword&&!ctx.g.file(ctx.path).locals.has('Object')&&!names.includes('Object'));
  const method=(c,name)=>ts.isCallExpression(c)&&ts.isPropertyAccessExpression(c.expression)&&!c.questionDotToken&&!c.expression.questionDotToken&&id(c.expression.expression,'Object')&&c.expression.name.text===name&&!c.typeArguments;
  if(ts.isExpressionStatement(s)){
    const c=s.expression;proof(ps.length===3&&f.type.kind===K.VoidKeyword&&!map.readonly&&map.value==='T'&&reference(ps[2].type)&&ps[2].type.typeName.text===p.name.text&&method(c,'defineProperty')&&c.arguments.length===3);
    proof(id(c.arguments[0],names[0])&&id(c.arguments[1],names[1])&&ts.isObjectLiteralExpression(c.arguments[2]));
    const properties=new Map();for(const m of c.arguments[2].properties){proof((ts.isPropertyAssignment(m)||ts.isShorthandPropertyAssignment(m))&&ts.isIdentifier(m.name)&&!properties.has(m.name.text));properties.set(m.name.text,m.initializer??m.name);}
    proof(properties.size===4&&id(properties.get('value'),names[2])&&['enumerable','configurable','writable'].every(k=>properties.get(k)?.kind===K.TrueKeyword));
    return {kind:'dictionary-define',params:[mapName,wire,'T'],result:'()',body:'<T>(a0:&'+mapName+',a1:&'+wire+',a2:T){a0.set(a1.clone(),a2)}'};
  }
  proof(ts.isReturnStatement(s)&&s.expression&&ts.isConditionalExpression(s.expression)&&ps.length===4&&ps[2].type.kind===K.StringKeyword&&map.value==='crate::public_types::Unknown');const e=s.expression,has=e.condition,read=e.whenTrue;
  proof(method(has,'hasOwn')&&has.arguments.length===2&&id(has.arguments[0],names[0])&&id(has.arguments[1],names[1])&&id(e.whenFalse,'undefined')&&!ctx.g.file(ctx.path).locals.has('undefined')&&!names.includes('undefined'));
  proof(ts.isCallExpression(read)&&id(read.expression,names[3])&&!read.questionDotToken&&!read.typeArguments&&read.arguments.length===2);const [get,path]=read.arguments;
  proof(ts.isElementAccessExpression(get)&&!get.questionDotToken&&id(get.expression,names[0])&&id(get.argumentExpression,names[1]));
  proof(ts.isTemplateExpression(path)&&path.templateSpans.length===2&&id(path.templateSpans[0].expression,names[2])&&id(path.templateSpans[1].expression,names[1]));
  const sig=ps[3].type;proof(ts.isFunctionTypeNode(sig)&&!sig.typeParameters&&sig.parameters.length===2&&sig.parameters[0].type?.kind===K.UnknownKeyword&&sig.parameters[1].type?.kind===K.StringKeyword&&sig.parameters.every(a=>!a.dotDotDotToken&&!a.questionToken)&&reference(sig.type)&&sig.type.typeName.text===p.name.text&&ts.isUnionTypeNode(f.type)&&f.type.types.length===2&&f.type.types.some(t=>t.kind===K.UndefinedKeyword)&&f.type.types.some(t=>reference(t)&&t.typeName.text===p.name.text));
  const chunks=[path.head.text,2,path.templateSpans[0].literal.text,1,path.templateSpans[1].literal.text],text=chunks.map(x=>typeof x==='number'?'key.extend_from_slice(&a'+x+'.0);':'key.extend_from_slice(&['+units(x).join(',')+']);').join('');
  return {kind:'dictionary-read',params:[mapName,wire,wire,'callback'],result:'crate::public_types::MaybeUndefined<T>',body:'<T,E>(a0:&'+mapName+',a1:&'+wire+',a2:&'+wire+',read:&mut impl FnMut(crate::public_types::Unknown,'+wire+')->Result<T,E>)->Result<crate::public_types::MaybeUndefined<T>,E>{use crate::public_types::{MaybeMissing,MaybeUndefined};match a0.get_own(&a1.0){MaybeMissing::Missing=>Ok(MaybeUndefined::Undefined),MaybeMissing::Present(value)=>{let mut key=Vec::new();'+text+'read(value,crate::wire::WireText(key)).map(MaybeUndefined::Value)}}}'};
}
export function addPublicRecordFlow(sources,compositions,{eligible,occupied,g,modules,coverage,writes}){
  const model=types(compositions),byName=compositions.bodyTypes,functions=new Map(),rows=[],blocked=new Set();
  const follow=(p,n,space='type')=>g.safe(g.at(p,n,space));
  for(const path of eligible.keys()){
    if(!sources.has(path)||!sources.get(path).includes('function'))continue;
    const file=g.file(path).tree;if(file.isDeclarationFile||file.parseDiagnostics.length||!ts.isExternalModule(file))continue;
    for(const f of file.statements)if(ts.isFunctionDeclaration(f)&&plain(f.name?.text)&&f.body&&f.type&&!f.asteriskToken&&!f.modifiers?.some(m=>m.kind!==K.ExportKeyword)&&f.parameters.every(p=>ts.isIdentifier(p.name)&&p.name.text!=='this'&&p.type&&!p.questionToken&&!p.initializer&&!p.dotDotDotToken&&!p.modifiers)&&new Set(f.parameters.map(p=>p.name.text)).size===f.parameters.length){
      try{if(follow(path,f.name.text,'runtime').node!==f)continue;}catch(e){if(e!==unrepresented)throw e;continue;}
      rows.push({path,file,f});
    }
  }
  function pass(emit){for(const {path,file,f}of rows){
    const name=f.name.text,k=key(path,name);
    if(functions.has(k)||blocked.has(k)||occupied.get(path)?.has(name)||modules.get(path)?.functions.some(t=>t.name===name))continue;
    const deps=new Set(),bindings=new Map(),ctx={path,g,compositions,model,deps,checked(n,home=path){
      const d=g.safe(g.qualified(home,n));for(const p of g.traceQualified(home,n))deps.add(p);return d;
    },owner(n,home=path){proof(!f.parameters.some(p=>p.name.text===n.text));const d=follow(home,n.text,'runtime');for(const p of g.traceQualified(home,n,'runtime'))deps.add(p);const owner=functions.get(key(d.path,d.name));if(owner){bindings.set(n.text,{local:n.text,path:d.path,name:d.name});for(const path of owner.dependencies)deps.add(path);}return owner;},
    type(t,home=path,seen=new Set()){
      proof(t&&!seen.has(t));const next=new Set(seen).add(t);
      const prim=primitive(t);if(prim)return model.value(prim);
      if(ts.isArrayTypeNode(t)||ts.isTypeOperatorNode(t)&&t.operator===K.ReadonlyKeyword&&ts.isArrayTypeNode(t.type)){
        const ro=!ts.isArrayTypeNode(t),v=ctx.type((ro?t.type:t).elementType,home,next);
        return {rust:'crate::public_types::'+(ro?'ReadonlyArray':'NativeArray')+'<'+v.rust+'>',element:v};
      }
      proof(ts.isTypeReferenceNode(t));const d=ctx.checked(t.typeName,home),v=byName.get(key(d.path,d.name));for(const owner of v?.owners??[])deps.add(owner);
      if(v?.parameters){proof(t.typeArguments?.length===v.parameters.length);const args=t.typeArguments.map(a=>ctx.type(a,home,next));proof(v.parameters.every((p,i)=>p.bound!=='string'||args[i].stringType||args[i].nominal?.primitive==='String'||args[i].rust===wire));const env=new Map(v.parameters.map((p,i)=>[p.name,args[i]]));return {...applyTemplate(v,env),parameters:undefined};}
      if(v?.rust&&!t.typeArguments)return {...v,rust:abs(v.rust)};
      proof(ts.isTypeAliasDeclaration(d.node)&&!d.node.typeParameters&&!t.typeArguments);return ctx.type(d.node.type,d.path,next);
    }};
    let info;try{info=emit(ctx,f);if(writes(file,new Set([name]))){blocked.add(k);continue;}}catch(e){if(e!==unrepresented)throw e;continue;}
    for(const p of info.dependencies??[])deps.add(p);deps.delete(path);
    const symbol='F_'+name,{body,...data}=info,record={name,symbol,exported:isPublic(f),line:file.getLineAndCharacterOfPosition(f.getStart()).line+1,start:f.getStart(),end:f.end,scope:'after module initialization; native data, UTF-16 strings and unmodified intrinsics',...data,dependencies:[...deps].sort(),bindings:[...bindings.values()],dataflow:true};
    functions.set(k,{...record,path,fn:'crate::public_record_consumers::'+wireModuleId(path)+'::'+symbol});
    let m=modules.get(path);if(!m){m={whole:false,rust:'#![allow(non_snake_case,unused_parens)]\n',functions:[],dependencies:[]};modules.set(path,m);coverage.filesEmitted++;}
    m.rust+='\npub fn '+symbol+body+'\n';m.functions.push(record);m.dependencies=[...new Set([...m.dependencies,...deps])].sort();
    coverage.generated++;coverage.kinds[info.kind]=(coverage.kinds[info.kind]??0)+1;
  }}
  for(const rule of [guard,wrapper,dictionary,recordTransform]){
    let prior;do{prior=functions.size;pass(rule);}while(functions.size!==prior);
  }
}

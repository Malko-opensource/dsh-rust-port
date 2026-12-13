import ts from 'typescript';
import {units} from './language.mjs';
import {proof,unrepresented} from './public-type-graph.mjs';
const K=ts.SyntaxKind;
const string=n=>n&&ts.isStringLiteralLike(n);
const keyName=n=>{proof(n&&(ts.isIdentifier(n)||ts.isStringLiteral(n)));return n.text;};
const vector=s=>'vec!['+units(s).join(',')+']';
const pair=(path,t,env=new Map())=>({path,t,env});
function resolve(ctx,param,seen=new Set()){
  const {path,t,env}=param;proof(t&&!seen.has(t));seen=new Set(seen).add(t);
  if(ts.isParenthesizedTypeNode(t))return resolve(ctx,pair(path,t.type,env),seen);
  if(!ts.isTypeReferenceNode(t))return param;
  if(ts.isIdentifier(t.typeName)&&env.has(t.typeName.text)){
    proof(!t.typeArguments);return resolve(ctx,env.get(t.typeName.text),seen);
  }
  const d=ctx.checked(ctx,path,t),node=d.node,params=node.typeParameters??[],args=t.typeArguments??[];
  proof(params.length===args.length);const next=new Map();
  for(const [i,p]of params.entries()){
    proof(!p.modifiers&&(!p.constraint||p.constraint.kind===K.StringKeyword));
    const name=p.name.text;proof(!next.has(name));next.set(name,pair(path,args[i],env));
  }
  proof(ts.isInterfaceDeclaration(node)||ts.isTypeAliasDeclaration(node));
  if(ts.isTypeAliasDeclaration(node))return resolve(ctx,pair(d.path,node.type,next),seen);
  proof(!node.heritageClauses);return pair(d.path,node,next);
}
function keyDomain(ctx,raw,seen=new Set()){
  const {path,t,env}=resolve(ctx,raw);proof(!seen.has(t));seen=new Set(seen).add(t);
  if(t.kind===K.StringKeyword)return null;
  if(ts.isLiteralTypeNode(t)&&string(t.literal))return [t.literal.text];
  if(ts.isUnionTypeNode(t)){
    const ds=t.types.map(n=>keyDomain(ctx,pair(path,n,env),seen));return ds.some(x=>x===null)?null:ds.flat();
  }
  proof(ts.isTypeOperatorNode(t)&&t.operator===K.KeyOfKeyword&&ts.isTypeQueryNode(t.type)&&ts.isIdentifier(t.type.exprName));
  const n=t.type.exprName.text,d=ctx.g.safe(ctx.g.at(path,n,'value')),v=d.node;
  for(const p of ctx.g.trace(path,n,true,'value'))ctx.deps.add(p);
  proof(ts.isVariableDeclaration(v)&&!v.type&&v.initializer&&ts.isVariableDeclarationList(v.parent)&&(v.parent.flags&ts.NodeFlags.BlockScoped)===ts.NodeFlags.Const);
  let obj=v.initializer;if(ts.isAsExpression(obj)&&obj.type.getText()==='const')obj=obj.expression;
  proof(ts.isObjectLiteralExpression(obj));
  return obj.properties.map(p=>{proof(ts.isPropertyAssignment(p));return keyName(p.name);});
}
// All callback results must fit the shared native object/value model. Arbitrary
// JS values (undefined, callable, bigint, symbol, accessors) are not assumed
// representable. A callback may still throw its original payload.
function dataShape(ctx,node,seen=new Set()){
  const {path,t,env}=resolve(ctx,node);proof(!seen.has(t));seen=new Set(seen).add(t);
  if([K.NumberKeyword,K.StringKeyword,K.BooleanKeyword].includes(t.kind))return;
  if(ts.isLiteralTypeNode(t)){proof(string(t.literal)||ts.isNumericLiteral(t.literal)||[K.TrueKeyword,K.FalseKeyword,K.NullKeyword].includes(t.literal.kind));return;}
  if(ts.isUnionTypeNode(t)){for(const child of t.types)dataShape(ctx,pair(path,child,env),seen);return;}
  proof(ts.isTypeLiteralNode(t)||ts.isInterfaceDeclaration(t));
  for(const m of t.members){
    if(ts.isIndexSignatureDeclaration(m))proof(m.parameters.length===1&&m.parameters[0].type?.kind===K.StringKeyword);
    else {proof(ts.isPropertySignature(m));keyName(m.name);}
    dataShape(ctx,pair(path,m.type,env),seen);
  }
}
function sig(ctx,raw){
  const {t,path,env}=resolve(ctx,raw);
  proof(ts.isFunctionTypeNode(t)&&!t.typeParameters&&t.parameters.length&&t.parameters.every((p,i)=>
    ts.isIdentifier(p.name)&&p.name.text!=='this'&&p.type&&!p.dotDotDotToken&&!p.initializer&&(i===0?!p.questionToken:!!p.questionToken)));
  const keys=keyDomain(ctx,pair(path,t.parameters[0].type,env)),output=pair(path,t.type,env);
  dataShape(ctx,output);return {keys,output};
}
// If the declared string field is an existing native contract, materialize
// its proven Rust variant before exposing it in the shared object model.
function nativeLiteral(ctx,arg,text,seen=new Set()){
  const {t,path,env}=arg;if(!t||seen.has(t)||!ts.isTypeReferenceNode(t))return;
  if(ts.isIdentifier(t.typeName)&&env.has(t.typeName.text)){
    if(t.typeArguments)return;
    return nativeLiteral(ctx,env.get(t.typeName.text),text,new Set(seen).add(t));
  }
  const d=ctx.checked(ctx,path,t),row=ctx.names.get(d.path+'\0'+d.name);
  if(!row?.stringAccess||!row.domain?.includes(text))return;
  const u='&['+units(text).join(',')+']',target=row.rust;
  if(row.stringAccess==='units')return target+'::from_units('+u+').expect("proven literal").units().to_vec()';
  if(row.stringAccess==='as_str')return target+'::ALL.iter().find(|q|q.as_str().encode_utf16().eq(('+u+').iter().copied())).expect("proven literal").as_str().encode_utf16().collect()';
}
function emitValue(ctx,expr,input,call,annotation,seen=new Set()){
  const resolved=resolve(ctx,annotation),{t,path,env}=resolved;
  if(string(expr)){
    const code=nativeLiteral(ctx,annotation,expr.text);if(code)return 'crate::data_values::Value::Text('+code+')';
  }
  if(ts.isIdentifier(expr)&&ctx.arrays?.has(expr.text)){
    const local=ctx.arrays.get(expr.text);
    const a=ts.isTypeOperatorNode(t)&&t.operator===K.ReadonlyKeyword?t.type:t;
    proof(ts.isArrayTypeNode(a));const dest=resolve(ctx,pair(path,a.elementType,env));
    proof(dest.t===local.element.t&&!dest.env.size&&!local.element.env.size);
    return local.code+'.clone()';
  }
  // Matching a union arm validates the expression without evaluating a
  // callback during conversion. Delayed evaluation is always in Rust.
  if(ts.isUnionTypeNode(t)&&!ts.isCallExpression(expr)){
    proof(!seen.has(t));const next=new Set(seen).add(t);
    for(const a of t.types)try{return emitValue(ctx,expr,input,call,pair(path,a,env),next);}catch(e){if(e!==unrepresented)throw e;}
    throw unrepresented;
  }
  if(ts.isCallExpression(expr)){
    proof(ts.isIdentifier(expr.expression)&&expr.expression.text===input&&!expr.typeArguments&&!expr.questionDotToken&&expr.arguments.length===1);
    const x=expr.arguments[0],arg=string(x)?{keys:[x.text],code:'&['+units(x.text).join(',')+']'}:ctx.keyArg?.(x);
    proof(arg&&(call.keys===null||arg.keys.every(k=>call.keys.includes(k))));
    const result=resolve(ctx,call.output);
    // No type parameters may remain free in the copied result.
    proof(t===result.t&&path===result.path&&!env.size&&!result.env.size || t.kind===K.StringKeyword&&result.t.kind===K.StringKeyword);
    return 'callback('+arg.code+')?';
  }
  if(string(expr)){
    proof(t.kind===K.StringKeyword||ts.isLiteralTypeNode(t)&&string(t.literal)&&t.literal.text===expr.text);
    return 'crate::data_values::Value::Text('+vector(expr.text)+')';
  }
  if(ts.isNumericLiteral(expr)){const n=Number(expr.text);proof(t.kind===K.NumberKeyword&&Number.isFinite(n));return 'crate::data_values::Value::Number('+n+'f64)';}
  if(expr.kind===K.TrueKeyword||expr.kind===K.FalseKeyword){
    proof(t.kind===K.BooleanKeyword||ts.isLiteralTypeNode(t)&&t.literal.kind===expr.kind);
    return 'crate::data_values::Value::Bool('+(expr.kind===K.TrueKeyword)+')';
  }
  if(expr.kind===K.NullKeyword){proof(ts.isLiteralTypeNode(t)&&t.literal.kind===K.NullKeyword);return 'crate::data_values::Value::Null';}
  if(ts.isArrayLiteralExpression(expr)){
    let a=t;if(ts.isTypeOperatorNode(t)&&t.operator===K.ReadonlyKeyword)a=t.type;proof(ts.isArrayTypeNode(a));
    return 'super::array(vec!['+expr.elements.map(e=>emitValue(ctx,e,input,call,pair(path,a.elementType,env))).join(', ')+'])';
  }
  proof(ts.isObjectLiteralExpression(expr)&&(ts.isInterfaceDeclaration(t)||ts.isTypeLiteralNode(t)));
  const fields=new Map();
  for(const m of t.members){proof(ts.isPropertySignature(m)&&m.type);const key=keyName(m.name);proof(!fields.has(key));fields.set(key,m);}
  const children=[],keys=new Set(),optionalKeys=new Set();let conditional=false;
  for(const p of expr.properties){
    if(ts.isSpreadAssignment(p)){
      proof(ctx.condition);let expr=p.expression;while(ts.isParenthesizedExpression(expr))expr=expr.expression;
      proof(ts.isConditionalExpression(expr)&&ts.isObjectLiteralExpression(expr.whenTrue)&&ts.isObjectLiteralExpression(expr.whenFalse));
      const emptyYes=!expr.whenTrue.properties.length,branch=emptyYes?expr.whenFalse:expr.whenTrue;
      proof(emptyYes!==!expr.whenFalse.properties.length);
      const entries=[];for(const sub of branch.properties){
        proof(ts.isPropertyAssignment(sub));const k=keyName(sub.name),m=proof(fields.get(k));
        proof(m.questionToken&&k!=='__proto__'&&!optionalKeys.has(k)&&!keys.has(k));optionalKeys.add(k);
        entries.push('properties.push(('+vector(k)+', '+emitValue(ctx,sub.initializer,input,call,pair(path,m.type,env))+'));');
      }
      children.push({when:(emptyYes?'!':'')+'('+ctx.condition(expr.condition)+')',entries});conditional=true;continue;
    }
    const shorthand=ts.isShorthandPropertyAssignment(p)&&ctx.arrays?.has(p.name.text)&&!p.objectAssignmentInitializer;
    proof(shorthand||ts.isPropertyAssignment(p));const key=keyName(p.name);proof(key!=='__proto__'&&!keys.has(key)&&!optionalKeys.has(key));keys.add(key);
    const m=proof(fields.get(key));children.push('('+vector(key)+', '+emitValue(ctx,shorthand?p.name:p.initializer,input,call,pair(path,m.type,env))+')');
  }
  proof([...fields].every(([k,m])=>m.questionToken||keys.has(k)));
  if(conditional)return '{let mut properties=Vec::new();'+children.map(v=>typeof v==='string'?'properties.push('+v+');':'if '+v.when+'{'+v.entries.join('')+'}').join('')+'super::object(properties)}';
  return 'super::object(vec!['+children.join(', ')+'])';
}
export function literalFactory(ctx,f){
  proof(f.parameters.length===1&&f.body.statements.length===1&&ts.isReturnStatement(f.body.statements[0]));
  const expr=f.body.statements[0].expression;proof(expr&&(ts.isObjectLiteralExpression(expr)||ts.isArrayLiteralExpression(expr)));
  const p=f.parameters[0],callback=sig(ctx,pair(ctx.path,p.type));
  const result=emitValue(ctx,expr,p.name.text,callback,pair(ctx.path,f.type));proof(result.includes('callback('));
  return {kind:'literal-callback-factory',params:[p.type.getText()],result:f.type.getText(),
    representation:'ordinary owned data values; aliased callback objects; one UTF-16 string argument per callback',
    body:'<E>(callback:&mut impl FnMut(&[u16])->Result<crate::data_values::Value,E>)->Result<crate::data_values::Value,E>{\n    Ok('+result+')\n}'};
}
export const factorySupport=`use crate::data_values::{Object,Value};
use std::{cell::RefCell,rc::Rc};
pub(super) fn object(properties:Vec<(Vec<u16>,Value)>)->Value {
    let mut obj=Object::default();
    for (key,value) in properties {obj.set(key,value);}
    Value::Object(Rc::new(RefCell::new(obj)))
}
pub(super) fn array(elements:Vec<Value>)->Value {Value::Array(Rc::new(RefCell::new(elements)))}
pub(super) fn push(array:&Value, value:Value){if let Value::Array(elements)=array{elements.borrow_mut().push(value)}else{unreachable!("verified local array")}}
`;

// A mutable local array is unobservable until returned. A push is retained
// only when its receiver is that exact local and its element is checked
// against the original element type. A throwing callback aborts immediately.
export function arrayBuilder(ctx,f){
  proof(f.parameters.length===2&&f.body.statements.length>=3);
  const [arg,cb]=f.parameters,view=ctx.propertyContext(ctx,f),callback=sig(ctx,pair(ctx.path,cb.type));
  const [first,...tail]=f.body.statements,ret=tail.pop();
  proof(ts.isVariableStatement(first)&&!first.modifiers&&(first.declarationList.flags&ts.NodeFlags.BlockScoped)===ts.NodeFlags.Const&&first.declarationList.declarations.length===1);
  const v=first.declarationList.declarations[0];proof(ts.isIdentifier(v.name)&&v.name.text!==arg.name.text&&v.name.text!==cb.name.text&&v.type&&
    ts.isArrayTypeNode(v.type)&&v.initializer&&ts.isArrayLiteralExpression(v.initializer)&&!v.initializer.elements.length&&
    ts.isReturnStatement(ret)&&ret.expression&&ts.isIdentifier(ret.expression)&&ret.expression.text===v.name.text&&ts.isArrayTypeNode(f.type));
  const element=pair(ctx.path,v.type.elementType),dest=resolve(ctx,element),returned=resolve(ctx,pair(ctx.path,f.type.elementType));
  proof(dest.t===returned.t&&!dest.env.size&&!returned.env.size);
  const lines=['let mut elements=Vec::new();'],callees=[];
  for(const s of tail){
    proof(ts.isIfStatement(s)&&!s.elseStatement);const guard=view.cond(s.expression),statement=s.thenStatement;
    proof(ts.isExpressionStatement(statement)&&ts.isCallExpression(statement.expression));const push=statement.expression;
    proof(!push.typeArguments&&!push.questionDotToken&&ts.isPropertyAccessExpression(push.expression)&&!push.expression.questionDotToken&&
      ts.isIdentifier(push.expression.expression)&&push.expression.expression.text===v.name.text&&push.expression.name.text==='push'&&push.arguments.length===1);
    const expr=push.arguments[0];let value;
    if(ts.isCallExpression(expr)){
      proof(!expr.typeArguments&&!expr.questionDotToken&&ts.isIdentifier(expr.expression)&&![arg.name.text,cb.name.text,v.name.text].includes(expr.expression.text)&&
        expr.arguments.length===1&&ts.isIdentifier(expr.arguments[0])&&expr.arguments[0].text===cb.name.text);
      const dep=proof(ctx.localFactories.get(expr.expression.text)),other=sig(ctx,pair(ctx.path,dep.f.parameters[0].type)),out=resolve(ctx,pair(ctx.path,dep.f.type));
      const a=resolve(ctx,callback.output),b=resolve(ctx,other.output);
      proof(dest.t===out.t&&!out.env.size&&a.t===b.t&&!a.env.size&&!b.env.size&&
        (callback.keys===null||other.keys!==null&&other.keys.every(k=>callback.keys.includes(k))));
      value=dep.symbol+'(callback)?';callees.push(expr.expression.text);
    }else value=emitValue(ctx,expr,cb.name.text,callback,element);
    lines.push('if '+guard+' { elements.push('+value+'); }');
  }
  lines.push('Ok(super::array(elements))');
  return {kind:'record-array-builder',params:[view.r.row.rust,cb.type.getText()],result:f.type.getText(),callees,
    body:'<E>(arg:&'+view.r.row.rust+',callback:&mut impl FnMut(&[u16])->Result<crate::data_values::Value,E>)->Result<crate::data_values::Value,E>{\n    '+lines.join('\n    ')+'\n}'};
}

export function flowFactory(ctx,f){
  proof(f.parameters.length===2&&f.body.statements.length>1);
  const [arg,cb]=f.parameters,view=ctx.propertyContext(ctx,f),callback=sig(ctx,pair(ctx.path,cb.type));
  const end=f.body.statements.at(-1);proof(ts.isReturnStatement(end)&&end.expression&&ts.isObjectLiteralExpression(end.expression));
  const arrays=new Map(),flags=new Map(),names=new Set(f.parameters.map(p=>p.name.text)),lines=[],callees=new Set();
  function keyArg(n){
    proof(ts.isCallExpression(n)&&!n.typeArguments&&!n.questionDotToken&&ts.isIdentifier(n.expression)&&!names.has(n.expression.text)&&
      n.arguments.length===1&&ts.isIdentifier(n.arguments[0])&&n.arguments[0].text===arg.name.text);
    const dep=proof(ctx.localDecisions.get(n.expression.text));
    proof(dep.info.params[0]===view.r.row.rust&&dep.info.result==='crate::wire::WireText');callees.add(n.expression.text);
    return {keys:dep.info.literals,code:'&'+dep.symbol+'(arg).0'};
  }
  function condition(n){
    if(ts.isParenthesizedExpression(n))return condition(n.expression);
    if(ts.isIdentifier(n))return proof(flags.get(n.text));
    if(ts.isBinaryExpression(n)){
      if(n.operatorToken.kind===K.AmpersandAmpersandToken||n.operatorToken.kind===K.BarBarToken)
        return '('+condition(n.left)+(n.operatorToken.kind===K.AmpersandAmpersandToken?' && ':' || ')+condition(n.right)+')';
      if([K.EqualsEqualsEqualsToken,K.ExclamationEqualsEqualsToken].includes(n.operatorToken.kind)&&ts.isCallExpression(n.left)&&string(n.right)){
        return '('+keyArg(n.left).code+(n.operatorToken.kind===K.EqualsEqualsEqualsToken?' == ':' != ')+'&'+vector(n.right.text)+')';
      }
    }
    return view.cond(n);
  }
  const scope={...ctx,arrays,condition,keyArg};
  for(const s of f.body.statements.slice(0,-1)){
    if(ts.isVariableStatement(s)){
      proof(!s.modifiers&&(s.declarationList.flags&ts.NodeFlags.BlockScoped)===ts.NodeFlags.Const&&s.declarationList.declarations.length===1);
      const d=s.declarationList.declarations[0];proof(ts.isIdentifier(d.name)&&!names.has(d.name.text)&&d.initializer);
      const name=d.name.text,code='local_'+names.size;
      // A later binding shadows earlier calls even before initialization.
      proof(!ctx.localDecisions.has(name)&&!ctx.localFactories.has(name));names.add(name);
      if(ts.isArrayLiteralExpression(d.initializer)){
        proof(!d.initializer.elements.length&&d.type&&ts.isArrayTypeNode(d.type));const source=pair(ctx.path,d.type.elementType);
        arrays.set(name,{code,source,element:resolve(ctx,source)});lines.push('let '+code+'=super::array(vec![]);');
      }else{
        proof(!d.type||d.type.kind===K.BooleanKeyword);const expr=condition(d.initializer);flags.set(name,code);lines.push('let '+code+'='+expr+';');
      }
      continue;
    }
    proof(ts.isIfStatement(s)&&!s.elseStatement&&ts.isExpressionStatement(s.thenStatement));
    const push=s.thenStatement.expression;
    proof(ts.isCallExpression(push)&&!push.typeArguments&&!push.questionDotToken&&push.arguments.length===1&&ts.isPropertyAccessExpression(push.expression)&&
      !push.expression.questionDotToken&&push.expression.name.text==='push'&&ts.isIdentifier(push.expression.expression));
    const list=proof(arrays.get(push.expression.expression.text)),expr=push.arguments[0];let element;
    if(ts.isCallExpression(expr)){
      proof(ts.isIdentifier(expr.expression)&&!names.has(expr.expression.text)&&!expr.typeArguments&&!expr.questionDotToken&&
        expr.arguments.length===1&&ts.isIdentifier(expr.arguments[0])&&expr.arguments[0].text===cb.name.text);
      const dep=proof(ctx.localFactories.get(expr.expression.text)),other=sig(ctx,pair(ctx.path,dep.f.parameters[0].type));
      const result=resolve(ctx,pair(ctx.path,dep.f.type)),a=resolve(ctx,callback.output),b=resolve(ctx,other.output);
      proof(list.element.t===result.t&&!result.env.size&&!list.element.env.size&&a.t===b.t&&!a.env.size&&!b.env.size&&
        (callback.keys===null||other.keys!==null&&other.keys.every(k=>callback.keys.includes(k))));
      callees.add(expr.expression.text);element=dep.symbol+'(callback)?';
    }else element=emitValue(scope,expr,cb.name.text,callback,list.source);
    lines.push('if '+condition(s.expression)+'{super::push(&'+list.code+', '+element+');}');
  }
  proof(arrays.size);lines.push('Ok('+emitValue(scope,end.expression,cb.name.text,callback,pair(ctx.path,f.type))+')');
  return {kind:'record-flow-factory',params:[view.r.row.rust,cb.type.getText()],result:f.type.getText(),callees:[...callees],
    body:'<E>(arg:&'+view.r.row.rust+',callback:&mut impl FnMut(&[u16])->Result<crate::data_values::Value,E>)->Result<crate::data_values::Value,E>{\n    '+lines.join('\n    ')+'\n}'};
}
